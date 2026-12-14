use thiserror::Error;

#[derive(Error, Debug)]
pub enum TaskError {
    #[error("current working directory doesn't exist or there is not enough permissions to use it")]
    InvalidDirectory,
    #[error("creating pty: {0}")]
    PtyCreationError(String),
    #[error("starting child process: {0}")]
    StartingChildProcessError(tokio::io::Error),
    #[error("writing message: {0}")]
    WriteError(tokio::io::Error),
    #[error("the task has already exited")]
    AlreadyExited,
    #[error("sending signal: {0}")]
    SendSignalError(rustix::io::Errno),
    #[error("task not found")]
    NotFound,
}
