
use thiserror::Error;


#[derive(Error, Debug)]
pub enum NqError {
    #[error("LogicError: {0}")]
    Logic(String),

}

