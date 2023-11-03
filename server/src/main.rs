use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::response::Html;
use axum::{response::IntoResponse, routing::get, Router, routing::post};
use clap::Parser;
use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::str::FromStr;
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
use nq_logic::db::*;

// Setup the command line interface with clap.
#[derive(Parser, Debug)]
#[clap(name = "server", about = "A server for our wasm project!")]
struct Opt {
    /// set the log level
    #[clap(short = 'l', long = "log", default_value = "debug")]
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

async fn test_db() -> Result<()> {
    let db = Database::new("db").await?;

    let sound = "/audio/bicycle-horn.mp3";

    db.add_player(Player::new("Lelleck", "#32CD32", sound)).await?; //green
    db.add_player(Player::new("Donnie", "#FFA500", sound)).await?; //orange
    db.add_player(Player::new("Mark", "#FF0000", sound)).await?; //red
    db.add_player(Player::new("Dani", "#1E90FF", sound)).await?; //blue
    db.add_player(Player::new("Tobi", "#181818", sound)).await?; //black
    db.add_player(Player::new("Manu", "#FFB6C1", sound)).await?; //pink

    let players = db.get_players().await?;
    let game: Game = Game::new("Test Game".to_string(), players.clone());
    db.create_game(&game).await?;
    let game2: Game = Game::new("Test Game2".to_string(), players);
    db.create_game(&game2).await?;

    for game in db.get_games().await? {
        dbg!(game);
    }

    let player = game.players.first().unwrap();
    let score = Score::new(game.clone(), player.clone(), 100);

    db.add_score(score).await?;

    let scores = db.get_scores(&game2).await?;
    dbg!(scores);

    Ok(())

}

#[tokio::main]
async fn main() -> Result<()> {
    let res = test_db().await;
    dbg!(res);
    // todo!("DB Test");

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
        .route(ApiLink::WSTimestamp.rel_url(), get(ws_handler))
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


