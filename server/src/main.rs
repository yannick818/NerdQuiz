mod buzzer_timings;
mod server;
mod websocket;
mod database;
mod prelude;
mod notes;
mod incognito;

use crate::prelude::*;

use std::sync::Arc;
use crate::database::surreal_db::*;

use server::start_server;

#[tokio::main]
async fn main() -> Result<()> {
    
    // Setup logging & RUST_LOG from args
    let level = tracing::Level::INFO;
    if std::env::var("RUST_LOG").is_err() {
        std::env::set_var("RUST_LOG", format!("{},hyper=info,mio=info", level.as_str()))
    }
    
    // enable console logging
    tracing_subscriber::fmt::init();
    
    let path = "/Users/ysteiner/Documents/workspaces/nerdquiz/database/nq.db";
    let db = Arc::new(Database::new(path).await?);

    // init notes
    if let Some(active_game) = db.get_active_game().await {
        notes::reset_notes(&active_game).await;
        incognito::reset_incognito(&active_game).await;
    }

    start_server(db).await?;

    Ok(())
}


