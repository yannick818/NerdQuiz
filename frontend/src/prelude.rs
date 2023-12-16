use std::num::ParseIntError;
use thiserror::Error;
use nq_logic::logic::api_links;
use charming::EchartsError;


pub use crate::error;
pub use log::info;

pub type Result<T> = std::result::Result<T, UIError>;

#[derive(Error, Debug)]
pub enum UIError {
    #[error("Error: {0}")]
    General(String),

    #[error("ApiError: {0}")]
    Api(#[from] api_links::Error),

    #[error("ParseIntError: {0}")]
    Parse(#[from] ParseIntError),

    #[error("ChartError: {0:#?}")]
    Chart(EchartsError),
}

impl From<EchartsError> for UIError {
    fn from(err: EchartsError) -> Self {
        Self::Chart(err)
    }
}


#[macro_export]
macro_rules! error {
    ($msg:expr $(, $arg:expr)*) => {
        {
            //HACK show lines?
            let log = format!($msg $(, $arg)*);
            log::error!("{log}");
            yew::platform::spawn_local(async move {
                let res = nq_logic::logic::api_links::send_log(log).await;
                if let Err(err) = res {
                    log::error!("Error sending log: {err}");
                }
            });
        }
    };
}

pub fn hook(info: &std::panic::PanicInfo) {
    error!("panic occurred: {}", info);
}


