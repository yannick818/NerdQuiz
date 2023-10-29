use thiserror::Error;

#[derive(Error, Debug)]
pub enum BackendError {
    #[error("Surreal Error: {0}")]
    SurrealError(#[from] surrealdb::Error),
}


pub type Result<T> = std::result::Result<T, BackendError>;