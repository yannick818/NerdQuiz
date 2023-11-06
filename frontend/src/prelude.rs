use std::num::ParseIntError;

use wasm_bindgen::JsValue;
use web_sys::console;
use thiserror::Error;
use nq_logic::logic::api_links::Error as ApiError;

pub type Result<T> = std::result::Result<T, UIError>;

#[derive(Error, Debug)]
pub enum UIError {
    #[error("Error: {0}")]
    General(String),

    #[error("ApiError: {0}")]
    Api(#[from] ApiError),

    #[error("ParseIntError: {0}")]
    Parse(#[from] ParseIntError),
}


pub fn log(msg: &str) {
    console::log_1(&JsValue::from_str(msg));
}