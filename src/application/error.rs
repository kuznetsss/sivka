use thiserror::Error;

use crate::tasks::TaskError;

#[derive(Debug, Error)]
pub enum ApplicationError {
    #[error("application is shutting down")]
    Shutdown,
    #[error(transparent)]
    TaskError(TaskError),
}

impl From<TaskError> for ApplicationError {
    fn from(value: TaskError) -> Self {
        Self::TaskError(value)
    }
}
