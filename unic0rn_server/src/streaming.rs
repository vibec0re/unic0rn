use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use tokio::io::AsyncWrite;
use uuid::Uuid;

use unic0rn_data::OutputType;

pub struct StreamWriter {
    repository: Arc<crate::repository::Repository>,
    uuid: Uuid,
    output_type: OutputType,
    tty_pipe: Option<Arc<crate::tty::InteractivePipe>>,
}

impl StreamWriter {
    pub fn new(
        repository: Arc<crate::repository::Repository>,
        uuid: Uuid,
        output_type: OutputType,
        tty_pipe: Option<Arc<crate::tty::InteractivePipe>>,
    ) -> Self {
        Self {
            repository,
            uuid,
            output_type,
            tty_pipe,
        }
    }
}

impl AsyncWrite for StreamWriter {
    fn poll_write(
        self: Pin<&mut Self>,
        _cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<Result<usize, std::io::Error>> {
        tracing::debug!("📝 StreamWriter::poll_write called with {} bytes for app {}", buf.len(), self.uuid);
        let data = buf.to_vec();
        let repository = self.repository.clone();
        let uuid = self.uuid;
        let output_type = self.output_type.clone();

        // If we have a TTY pipe, send output there for history and display
        if let Some(ref pipe) = self.tty_pipe {
            tracing::debug!("🔌 StreamWriter sending {} bytes to TTY pipe for app {}", data.len(), uuid);
            pipe.send_output(data.clone());
            // Don't also send to repository - TTY handles display
        } else {
            // No TTY - send to repository for normal display
            tokio::spawn(async move {
                tracing::debug!("🌊 STREAMING {} bytes in real-time!", data.len());
                repository.append_output(uuid, output_type, data).await;
            });
        }

        Poll::Ready(Ok(buf.len()))
    }

    fn poll_flush(
        self: Pin<&mut Self>,
        _cx: &mut Context<'_>,
    ) -> Poll<Result<(), std::io::Error>> {
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(
        self: Pin<&mut Self>,
        _cx: &mut Context<'_>,
    ) -> Poll<Result<(), std::io::Error>> {
        Poll::Ready(Ok(()))
    }
}