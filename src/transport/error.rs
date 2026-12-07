use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum TransportError {
    #[error("EOF")]
    Eof,

    #[error("unexpected symbols: {0}")]
    UnexpectedSymbols(String),

    #[error("IO error: {0}")]
    IoError(tokio::io::Error),

    #[error("opening unix socket '{1}': {0}")]
    UnixSocketError(tokio::io::Error, PathBuf),

    #[error("write error: {0}")]
    WriteError(String),

    #[error("parsing header: {0}")]
    HeaderParseError(String),
}

impl From<tokio::io::Error> for TransportError {
    fn from(value: tokio::io::Error) -> Self {
        match value.kind() {
            std::io::ErrorKind::UnexpectedEof => Self::Eof,
            _ => Self::IoError(value),
        }
    }
}

impl From<std::str::Utf8Error> for TransportError {
    fn from(value: std::str::Utf8Error) -> Self {
        Self::UnexpectedSymbols(value.to_string())
    }
}

impl<T> From<tokio::sync::mpsc::error::SendError<T>> for TransportError {
    fn from(value: tokio::sync::mpsc::error::SendError<T>) -> Self {
        Self::WriteError(value.to_string())
    }
}
