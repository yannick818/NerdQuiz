use thiserror::Error;
pub use crate::error;
pub use tracing::info;

#[derive(Error, Debug)]
pub enum BackendError {
    #[error("Surreal Error: {0}")]
    Surreal(#[from] surrealdb::Error),
    
    #[error("Thing Error: {0}")]
    Thing(#[from] surrealdb::err::Error),

    #[error("IO Error: {0}")]
    IO(#[from] std::io::Error),

}

pub type Result<T> = std::result::Result<T, BackendError>;

#[macro_export]
macro_rules! error {
    ($msg:expr, $($arg:expr),*) => {
        {
            dbg!();
            tracing::error!($msg, $($arg),*);
        }
    };
}
