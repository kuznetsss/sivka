use thiserror::Error;

#[derive(Error, Debug)]
pub enum ApiError {
    #[error("invalid jsonrpc version '{0}'. Only '2.0' is supported")]
    InvalidRpcJsonVersion(String),
}
