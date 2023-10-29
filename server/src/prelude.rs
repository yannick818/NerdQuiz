use thiserror::Error;

#[derive(Error, Debug)]
pub enum BackendError {
    #[error("Surreal Error: {0}")]
    SurrealError(#[from] surrealdb::Error),

    #[error("Database Error: {0}")]
    DbError(String)
}


pub type Result<T> = std::result::Result<T, BackendError>;