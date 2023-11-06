use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::response::Html;
use axum::{response::IntoResponse, routing::get, Router, routing::post};
use clap::Parser;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::Arc;
use tokio::fs;
use tower::{ServiceBuilder, ServiceExt};
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;
mod buzzer_timings;
use crate::buzzer_timings::*;
use nq_logic::logic::api_links::ApiLink;
mod websocket;
use crate::websocket::*;
mod database;
use crate::database::surreal_db::*;
mod prelude;
use crate::prelude::*;
use crate::database::db_calls::*;

//TODO Organize imports plugin
//TODO export router

// Setup the command line interface with clap.
#[derive(Parser, Debug)]
#[clap(name = "server", about = "A server for our wasm project!")]
struct Opt {
    /// set the log level
    #[clap(short = 'l', long = "log", default_value = "Info")]
    log_level: String,

    // TODO macOS Firewall
    /// set the listen addr
    #[clap(short = 'a', long = "addr", default_value = "0.0.0.0")]
    addr: String,

    /// set the listen port
    #[clap(short = 'p', long = "port", default_value = "8080")]
    port: u16,

    /// set the directory where static files are to be found
    #[clap(long = "static-dir", default_value = "dist")]
    static_dir: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    //TODO DB Path
    let db = Arc::new(Database::new("db").await?);

    let opt = Opt::parse();

    // Setup logging & RUST_LOG from args
    if std::env::var("RUST_LOG").is_err() {
        std::env::set_var("RUST_LOG", format!("{},hyper=info,mio=info", opt.log_level))
    }
    // enable console logging
    tracing_subscriber::fmt::init();

    let app = Router::new()
        .route(ApiLink::AddTimestamp.rel_url(), post(add_timestamp))
        .route(ApiLink::GetTimestamp.rel_url(), get(get_timestamps))
        .route(ApiLink::DelTimestamp.rel_url(), post(del_timestamp))
        .route(ApiLink::ClearTimestamps.rel_url(), post(clear_timestamp))
        .route(ApiLink::WSTimestamp.rel_url(), get(ws_handler_timestamps))
        .route(ApiLink::WSScore.rel_url(), get(ws_handler_score))
        .route(ApiLink::GetGame.rel_url(), get( get_active_game).with_state(db.clone()))
        .route(ApiLink::GetScores.rel_url(), get( get_scores).with_state(db.clone()))
        .route(ApiLink::AddScores.rel_url(), post( add_scores).with_state(db.clone()))
        .route(ApiLink::DelScore.rel_url(), post( del_score).with_state(db.clone()))
        .fallback_service(get(|req: Request<Body>| async move {
            let res = ServeDir::new(&opt.static_dir).oneshot(req).await.expect("serve dir is infallible");
            let status = res.status();
            match status {
                // If we don't find a file corresponding to the path we serve index.html.
                // If you want to serve a 404 status code instead you can add a route check as shown in
                // https://github.com/rksm/axum-yew-setup/commit/a48abfc8a2947b226cc47cbb3001c8a68a0bb25e
                StatusCode::NOT_FOUND => {
                    let index_path = PathBuf::from(&opt.static_dir).join("index.html");
                    fs::read_to_string(index_path)
                        .await
                        .map(|index_content| (StatusCode::OK, Html(index_content)).into_response())
                        .unwrap_or_else(|err| {
                            tracing::error!("index.html not found: {err:#?}");
                            (StatusCode::INTERNAL_SERVER_ERROR, "index.html not found")
                                .into_response()
                        })
                }

                // path was found as a file in the static dir
                _ => res.into_response(),
            }
        }))
        .layer(ServiceBuilder::new().layer(TraceLayer::new_for_http()));

    let sock_addr = SocketAddr::from((
        IpAddr::from_str(opt.addr.as_str()).expect("IP should be correct"),
        opt.port,
    ));

    tracing::info!("listening on http://{}", sock_addr);

    axum::Server::bind(&sock_addr)
        .serve(app.into_make_service())
        .await
        .expect("Server should bind");

    Ok(())
}


