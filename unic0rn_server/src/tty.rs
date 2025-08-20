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
    /// Buffer for stdin data from WebUI
    input_buffer: Arc<Mutex<VecDeque<u8>>>,
    
    /// Channel to send stdout/stderr data to WebUI
    output_sender: mpsc::UnboundedSender<(Uuid, Vec<u8>)>,
    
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
            output_sender,
            app_uuid,
            input_notify: Arc::new(Notify::new()),
            closed: Arc::new(Mutex::new(false)),
        }
    }
    
    /// Send input data from WebUI to WASI app stdin
    pub fn send_input(&self, data: &[u8]) -> io::Result<()> {
        if *self.closed.lock().unwrap() {
            return Err(io::Error::new(io::ErrorKind::BrokenPipe, "Pipe closed"));
        }
        
        // Convert \r to \n for Python
        let converted_data: Vec<u8> = data.iter().map(|&b| {
            if b == 13 { 10 } else { b }  // Convert CR (13) to LF (10)
        }).collect();
        
        {
            let mut buffer = self.input_buffer.lock().unwrap();
            buffer.extend(&converted_data);
            tracing::info!("🔌 Added {} bytes to TTY input buffer: {:?} (as string: {:?}), total: {} bytes", 
                converted_data.len(), converted_data, String::from_utf8_lossy(&converted_data), buffer.len());
        }
        
        // Wake any waiting readers
        self.input_notify.notify_one();
        tracing::info!("🔔 Notified waiting readers");
        Ok(())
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
        
        // Send output data to WebUI via channel
        if let Err(_) = self.output_sender.send((self.app_uuid, buf.to_vec())) {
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