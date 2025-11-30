use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use thiserror::Error;
use uuid::Uuid;

#[derive(Error, Debug)]
pub enum IpcError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Connection closed")]
    ConnectionClosed,
}

/// Messages sent from main process to tab process
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MainToTab {
    /// Navigate to a URL
    Navigate { url: String },
    /// Reload the current page
    Reload,
    /// Go back in history
    GoBack,
    /// Go forward in history
    GoForward,
    /// Stop loading
    Stop,
    /// Shutdown the tab process
    Shutdown,
    /// Ping for health check
    Ping,
}

/// Messages sent from tab process to main process
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TabToMain {
    /// Tab is ready and initialized
    Ready { tab_id: Uuid },
    /// URL has changed
    UrlChanged { url: String },
    /// Page title has changed
    TitleChanged { title: String },
    /// Page load progress
    LoadProgress { progress: f64 },
    /// Page load started
    LoadStarted,
    /// Page load finished
    LoadFinished,
    /// Error occurred
    Error { message: String },
    /// Pong response to ping
    Pong,
    /// Tab process is shutting down
    ShuttingDown,
}

/// IPC channel for bidirectional communication
pub struct IpcChannel {
    stream: UnixStream,
    reader: BufReader<UnixStream>,
}

impl IpcChannel {
    /// Create a new IPC channel from a Unix stream
    pub fn new(stream: UnixStream) -> Result<Self, IpcError> {
        let reader_stream = stream.try_clone()?;
        Ok(Self {
            stream,
            reader: BufReader::new(reader_stream),
        })
    }

    /// Send a message (generic over message type)
    pub fn send<T: Serialize>(&mut self, message: &T) -> Result<(), IpcError> {
        let json = serde_json::to_string(message)?;
        writeln!(self.stream, "{}", json)?;
        self.stream.flush()?;
        Ok(())
    }

    /// Receive a message (generic over message type)
    pub fn recv<T: for<'de> Deserialize<'de>>(&mut self) -> Result<T, IpcError> {
        let mut line = String::new();
        let bytes_read = self.reader.read_line(&mut line)?;
        
        if bytes_read == 0 {
            return Err(IpcError::ConnectionClosed);
        }

        let message = serde_json::from_str(line.trim())?;
        Ok(message)
    }

    /// Try to receive a message without blocking (returns None if no message available)
    pub fn try_recv<T: for<'de> Deserialize<'de>>(&mut self) -> Result<Option<T>, IpcError> {
        // Set non-blocking mode temporarily
        self.stream.set_nonblocking(true)?;
        
        let mut line = String::new();
        let result = match self.reader.read_line(&mut line) {
            Ok(0) => Err(IpcError::ConnectionClosed),
            Ok(_) => {
                let message = serde_json::from_str(line.trim())?;
                Ok(Some(message))
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => Ok(None),
            Err(e) => Err(IpcError::Io(e)),
        };

        // Restore blocking mode
        self.stream.set_nonblocking(false)?;
        result
    }

    /// Get the underlying stream (for polling/select)
    pub fn as_raw_fd(&self) -> std::os::unix::io::RawFd {
        use std::os::unix::io::AsRawFd;
        self.stream.as_raw_fd()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixStream;

    #[test]
    fn test_ipc_communication() {
        let (stream1, stream2) = UnixStream::pair().unwrap();
        
        let mut channel1 = IpcChannel::new(stream1).unwrap();
        let mut channel2 = IpcChannel::new(stream2).unwrap();

        // Test MainToTab message
        let msg = MainToTab::Navigate {
            url: "https://example.com".to_string(),
        };
        channel1.send(&msg).unwrap();
        
        let received: MainToTab = channel2.recv().unwrap();
        match received {
            MainToTab::Navigate { url } => assert_eq!(url, "https://example.com"),
            _ => panic!("Wrong message type"),
        }

        // Test TabToMain message
        let msg = TabToMain::TitleChanged {
            title: "Example Domain".to_string(),
        };
        channel2.send(&msg).unwrap();
        
        let received: TabToMain = channel1.recv().unwrap();
        match received {
            TabToMain::TitleChanged { title } => assert_eq!(title, "Example Domain"),
            _ => panic!("Wrong message type"),
        }
    }
}
