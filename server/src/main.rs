mod buzzer_timings;
mod server;
mod websocket;
mod database;
mod prelude;

use crate::prelude::*;

use std::sync::Arc;
use crate::database::surreal_db::*;

use server::start_server;

#[tokio::main]
async fn main() -> Result<()> {
    //TODO DB Path
    let db = Arc::new(Database::new("db").await?);

    // Setup logging & RUST_LOG from args
    if std::env::var("RUST_LOG").is_err() {
        std::env::set_var("RUST_LOG", format!("{},hyper=info,mio=info", "Info"))
    }

    // enable console logging
    tracing_subscriber::fmt::init();

    start_server(db).await?;

    Ok(())
}


