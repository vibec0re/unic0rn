use std::collections::VecDeque;
use std::io::{self, Read, Write};
use std::sync::{Arc, Mutex};
use tokio::sync::{mpsc, Notify};
use uuid::Uuid;
// Will implement WASI stream traits later
// use wasmtime_wasi::{StdinStream, StdoutStream, HostInputStream, HostOutputStream, StreamError};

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
        
        {
            let mut buffer = self.input_buffer.lock().unwrap();
            buffer.extend(data);
        }
        
        // Wake any waiting readers
        self.input_notify.notify_one();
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
            return Err(io::Error::new(io::ErrorKind::WouldBlock, "No input available"));
        }
        
        let bytes_to_read = std::cmp::min(buf.len(), input.len());
        for i in 0..bytes_to_read {
            buf[i] = input.pop_front().unwrap();
        }
        
        tracing::debug!("🔌 TTY read {} bytes from stdin buffer", bytes_to_read);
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