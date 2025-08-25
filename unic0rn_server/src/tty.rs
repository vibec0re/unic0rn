use std::collections::VecDeque;
use std::io::{self, Read, Write};
use std::sync::{Arc, Mutex};
use tokio::sync::{mpsc, Notify};
use uuid::Uuid;
use wasmtime_wasi::{AsyncStdinStream};
use wasmtime_wasi::pipe::AsyncReadStream;
use tokio::io::{AsyncRead, ReadBuf};
use std::pin::Pin;
use std::task::{Context, Poll};

/// Bidirectional pipe for interactive TTY communication with WASI apps
#[derive(Clone)]
pub struct InteractivePipe {
    /// Buffer for stdin data from WebUI (complete lines ready for Python)
    input_buffer: Arc<Mutex<VecDeque<u8>>>,
    
    /// Line buffer for accumulating input until newline
    line_buffer: Arc<Mutex<Vec<u8>>>,
    
    /// Channel to send stdout/stderr data to WebUI
    output_sender: Arc<Mutex<mpsc::UnboundedSender<(Uuid, Vec<u8>)>>>,
    
    /// Terminal output history for replay on reconnect
    output_history: Arc<Mutex<Vec<u8>>>,
    
    /// App UUID for routing output
    app_uuid: Uuid,
    
    /// Notify waiting readers when input arrives
    input_notify: Arc<Notify>,
    
    /// Track if pipe is closed
    closed: Arc<Mutex<bool>>,
}

impl InteractivePipe {
    /// Create new interactive pipe
    pub fn new(
        output_sender: mpsc::UnboundedSender<(Uuid, Vec<u8>)>,
        app_uuid: Uuid,
    ) -> Self {
        Self {
            input_buffer: Arc::new(Mutex::new(VecDeque::new())),
            line_buffer: Arc::new(Mutex::new(Vec::new())),
            output_sender: Arc::new(Mutex::new(output_sender)),
            output_history: Arc::new(Mutex::new(Vec::new())),
            app_uuid,
            input_notify: Arc::new(Notify::new()),
            closed: Arc::new(Mutex::new(false)),
        }
    }
    
    /// Update the output sender when a new WebSocket client connects
    pub fn update_output_sender(&self, new_sender: mpsc::UnboundedSender<(Uuid, Vec<u8>)>) {
        tracing::info!("🔄 Updating TTY output sender for app {}", self.app_uuid);
        
        // Send buffered output history to the new client BEFORE updating the sender
        let history = self.output_history.lock().unwrap();
        if !history.is_empty() {
            tracing::info!("📜 Sending {} bytes of TTY history to new client", history.len());
            let _ = new_sender.send((self.app_uuid, history.clone()));
        }
        drop(history); // Release the lock
        
        // Now update the sender
        *self.output_sender.lock().unwrap() = new_sender;
    }
    
    /// Send output to UI and save to history
    pub fn send_output(&self, data: Vec<u8>) {
        tracing::debug!("📤 InteractivePipe::send_output called with {} bytes for app {}", data.len(), self.app_uuid);
        // Save to history
        self.output_history.lock().unwrap().extend(&data);
        // Send to UI
        match self.output_sender.lock().unwrap().send((self.app_uuid, data.clone())) {
            Ok(()) => tracing::debug!("✅ Sent {} bytes to TTY output channel", data.len()),
            Err(e) => tracing::error!("❌ Failed to send to TTY output channel: {:?}", e),
        }
    }
    
    /// Send input data from WebUI to WASI app stdin
    pub fn send_input(&self, data: &[u8]) -> io::Result<()> {
        if *self.closed.lock().unwrap() {
            return Err(io::Error::new(io::ErrorKind::BrokenPipe, "Pipe closed"));
        }
        
        tracing::info!("📥 TTY received {} bytes from UI: {:?}", data.len(), data);
        
        // Process each byte
        for &byte in data {
            // Handle backspace (0x7F DEL or 0x08 BS)
            if byte == 0x7F || byte == 0x08 {
                let mut line_buf = self.line_buffer.lock().unwrap();
                if !line_buf.is_empty() {
                    // Remove last character from line buffer
                    line_buf.pop();
                    // Echo backspace sequence to UI: move back, space, move back
                    self.send_output(vec![0x08, b' ', 0x08]);
                    tracing::info!("⌫ Backspace - removed char from line buffer, {} chars remaining", line_buf.len());
                }
            }
            // Handle Tab - special handling for tab completion
            else if byte == b'\t' {
                let mut line_buf = self.line_buffer.lock().unwrap();
                
                // If line buffer has content, send it with tab for completion
                if !line_buf.is_empty() {
                    // Add tab to trigger completion
                    line_buf.push(b'\t');
                    
                    // Send to Python without newline - let Python handle tab completion
                    let mut input_buf = self.input_buffer.lock().unwrap();
                    input_buf.extend(line_buf.iter());
                    
                    tracing::info!("↹ Tab completion request: {:?}", 
                        String::from_utf8_lossy(&line_buf));
                    
                    // Don't clear line buffer - Python might send back completion
                    
                    // Wake readers
                    self.input_notify.notify_one();
                } else {
                    // Empty tab - just indent
                    line_buf.push(b'\t');
                    // Echo spaces for visual indent (4 spaces)
                    self.send_output(vec![b' ', b' ', b' ', b' ']);
                }
            }
            // Handle Enter/Return (CR or LF)
            else if byte == 13 || byte == 10 {
                let mut line_buf = self.line_buffer.lock().unwrap();
                
                // Don't add empty lines if buffer is empty (initial Enter press)
                if line_buf.is_empty() {
                    // Just echo newline for empty input
                    self.send_output(vec![b'\r', b'\n']);
                    
                    // Send empty line with just newline to Python
                    let mut input_buf = self.input_buffer.lock().unwrap();
                    input_buf.push_back(b'\n');
                    
                    // Wake any waiting readers
                    self.input_notify.notify_one();
                    tracing::info!("↩️ Empty line - sent newline to Python");
                } else {
                    // Add newline to complete the line
                    line_buf.push(b'\n');
                    
                    // Move complete line to input buffer for Python
                    {
                        let mut input_buf = self.input_buffer.lock().unwrap();
                        input_buf.extend(line_buf.iter());
                        tracing::info!("↩️ Line complete: {:?} - sent to Python stdin", 
                            String::from_utf8_lossy(&line_buf));
                    }
                    
                    // Clear line buffer for next line
                    line_buf.clear();
                    
                    // Echo newline to UI
                    self.send_output(vec![b'\r', b'\n']);
                    
                    // Wake any waiting readers
                    self.input_notify.notify_one();
                    tracing::info!("🔔 Notified waiting readers");
                }
            }
            // Handle normal characters
            else {
                // Add to line buffer
                let mut line_buf = self.line_buffer.lock().unwrap();
                line_buf.push(byte);
                
                // Echo character back to UI immediately
                self.send_output(vec![byte]);
                
                tracing::info!("📝 Added '{}' to line buffer, {} chars total", 
                    byte as char, line_buf.len());
            }
        }
        
        Ok(())
    }
    
    
    /// Get the terminal output history for replay
    pub fn get_output_history(&self) -> Vec<u8> {
        self.output_history.lock().unwrap().clone()
    }
    
    /// Replay terminal history to a new connection
    pub fn replay_to(&self, sender: &mpsc::UnboundedSender<(Uuid, Vec<u8>)>) {
        let history = self.output_history.lock().unwrap();
        if !history.is_empty() {
            tracing::info!("📼 Replaying {} bytes of TTY history for app {}", history.len(), self.app_uuid);
            match sender.send((self.app_uuid, history.clone())) {
                Ok(()) => tracing::info!("✅ Successfully sent TTY history replay"),
                Err(e) => tracing::error!("❌ Failed to send TTY history: {:?}", e),
            }
        } else {
            tracing::warn!("⚠️ No TTY history to replay for app {}", self.app_uuid);
        }
    }
    
    /// Close the pipe
    pub fn close(&self) {
        *self.closed.lock().unwrap() = true;
        self.input_notify.notify_waiters();
    }
    
    /// Check if pipe is closed
    pub fn is_closed(&self) -> bool {
        *self.closed.lock().unwrap()
    }
}

impl Read for InteractivePipe {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.is_closed() {
            return Ok(0); // EOF
        }
        
        let mut input = self.input_buffer.lock().unwrap();
        if input.is_empty() {
            // No data available - would block in real scenario
            // For now, return WouldBlock to indicate no data
            tracing::debug!("🔌 InteractivePipe::read - no data, returning WouldBlock");
            return Err(io::Error::new(io::ErrorKind::WouldBlock, "No input available"));
        }
        
        let bytes_to_read = std::cmp::min(buf.len(), input.len());
        let mut read_data = Vec::new();
        for i in 0..bytes_to_read {
            let byte = input.pop_front().unwrap();
            buf[i] = byte;
            read_data.push(byte);
        }
        
        tracing::info!("🔌 InteractivePipe::read {} bytes: {:?} (as string: {:?}), {} remaining", 
            bytes_to_read, read_data, String::from_utf8_lossy(&read_data), input.len());
        Ok(bytes_to_read)
    }
}

impl Write for InteractivePipe {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.is_closed() {
            return Err(io::Error::new(io::ErrorKind::BrokenPipe, "Pipe closed"));
        }
        
        // Send output data to WebUI via channel (and save to history)
        self.send_output(buf.to_vec());
        
        // Check if send failed
        if false {  // send_output already handles errors internally
            tracing::warn!("⚠️ TTY output channel closed for app {}", self.app_uuid);
            return Err(io::Error::new(io::ErrorKind::BrokenPipe, "Output channel closed"));
        }
        
        tracing::debug!("🔌 TTY wrote {} bytes to stdout channel", buf.len());
        Ok(buf.len())
    }
    
    fn flush(&mut self) -> io::Result<()> {
        // Nothing to flush for channel-based output
        Ok(())
    }
}

/// Async wrapper for InteractivePipe to handle blocking reads
pub struct AsyncInteractivePipe {
    inner: InteractivePipe,
}

impl AsyncInteractivePipe {
    pub fn new(inner: InteractivePipe) -> Self {
        Self { inner }
    }
    
    /// Async read that waits for input
    pub async fn read_async(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        loop {
            match self.inner.read(buf) {
                Ok(n) => return Ok(n),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    // Wait for input to arrive
                    self.inner.input_notify.notified().await;
                    
                    // Check if closed while waiting
                    if self.inner.is_closed() {
                        return Ok(0); // EOF
                    }
                    
                    continue; // Try reading again
                }
                Err(e) => return Err(e),
            }
        }
    }
    
    /// Get the underlying pipe for writes
    pub fn inner_mut(&mut self) -> &mut InteractivePipe {
        &mut self.inner
    }
}

/// AsyncRead wrapper for InteractivePipe
pub struct AsyncInteractivePipeReader {
    pipe: InteractivePipe,
    waker: Arc<Mutex<Option<std::task::Waker>>>,
}

impl AsyncInteractivePipeReader {
    pub fn new(pipe: InteractivePipe) -> Self {
        // Set up a task to wake when input arrives
        let waker: Arc<Mutex<Option<std::task::Waker>>> = Arc::new(Mutex::new(None));
        let waker_clone = waker.clone();
        let notify = pipe.input_notify.clone();
        
        // Spawn a task that wakes the reader when data arrives
        tokio::spawn(async move {
            loop {
                notify.notified().await;
                tracing::info!("🔔 Waker task notified!");
                if let Some(w) = waker_clone.lock().unwrap().take() {
                    tracing::info!("🎯 Waking AsyncRead task!");
                    w.wake();
                } else {
                    tracing::warn!("⚠️ No waker stored to wake!");
                }
            }
        });
        
        Self { pipe, waker }
    }
}

impl AsyncRead for AsyncInteractivePipeReader {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        // Check if pipe is closed first
        if self.pipe.is_closed() {
            // Only return EOF if pipe is actually closed
            return Poll::Ready(Ok(()));
        }
        
        // Try to read from the pipe
        let mut temp_buf = vec![0u8; buf.remaining()];
        match self.pipe.read(&mut temp_buf) {
            Ok(n) if n > 0 => {
                buf.put_slice(&temp_buf[..n]);
                tracing::info!("🔌 AsyncRead got {} bytes from TTY pipe, passing to Python", n);
                Poll::Ready(Ok(()))
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                // No data available, store waker and return pending
                *self.waker.lock().unwrap() = Some(cx.waker().clone());
                tracing::info!("💤 AsyncRead blocked, stored waker, returning Pending");
                Poll::Pending
            }
            Ok(0) => {
                // Should not happen with our pipe implementation
                // Store waker and return pending
                *self.waker.lock().unwrap() = Some(cx.waker().clone());
                Poll::Pending
            }
            Ok(_) => {
                // Unexpected
                *self.waker.lock().unwrap() = Some(cx.waker().clone());
                Poll::Pending
            }
            Err(e) => Poll::Ready(Err(e)),
        }
    }
}

/// Create a WASI stdin stream from InteractivePipe
pub fn create_tty_stdin(pipe: InteractivePipe) -> AsyncStdinStream {
    let reader = AsyncInteractivePipeReader::new(pipe);
    let stream = AsyncReadStream::new(reader);
    AsyncStdinStream::new(stream)
}