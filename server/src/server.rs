use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::response::Html;
use axum::{response::IntoResponse, routing::get, routing::post, Router};

use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::Arc;

use tokio::fs;

use tower::{ServiceBuilder, ServiceExt};
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;

use nq_logic::logic::api_links::ApiLink;

use crate::buzzer_timings::*;
use crate::database::db_calls::*;
use crate::database::surreal_db::*;
use crate::prelude::*;
use crate::websocket::*;
use crate::notes::*;
use crate::inkognito::*;

const DEFAULT_STATIC_DIR: &str = "dist";

pub async fn start_server(db: Arc<Database>) -> Result<()> {
    let app = Router::new()
        .route(ApiLink::AddTimestamp.rel_url(), post(add_timestamp))
        .route(ApiLink::GetTimestamp.rel_url(), get(get_timestamps))
        .route(ApiLink::DelTimestamp.rel_url(), post(del_timestamp))
        .route(
            ApiLink::DelTimestampPlayer.rel_url(),
            post(del_timestamp_player),
        )
        .route(ApiLink::ClearTimestamps.rel_url(), post(clear_timestamp))
        .route(ApiLink::WSTimestamp.rel_url(), get(ws_handler_timestamps))
        .route(ApiLink::WSScore.rel_url(), get(ws_handler_score))
        .route(
            ApiLink::GetGame.rel_url(),
            get(get_active_game).with_state(db.clone()),
        )
        .route(
            ApiLink::SetGame.rel_url(),
            post(set_active_game).with_state(db.clone()),
        )
        .route(
            ApiLink::ChangeGame.rel_url(),
            post(change_game).with_state(db.clone()),
        )
        .route(
            ApiLink::ChangePlayer.rel_url(),
            post(change_player).with_state(db.clone()),
        )
        .route(
            ApiLink::GetSetup.rel_url(),
            get(get_game_setup).with_state(db.clone()),
        )
        .route(ApiLink::NewPlayer.rel_url(), post(new_player).with_state(db.clone()))
        .route(ApiLink::NewGame.rel_url(), post(new_game).with_state(db.clone()))
        .route(
            ApiLink::GetScores.rel_url(),
            get(get_scores).with_state(db.clone()),
        )
        .route(
            ApiLink::AddScores.rel_url(),
            post(add_scores).with_state(db.clone()),
        )
        .route(
            ApiLink::DelScore.rel_url(),
            post(del_score).with_state(db.clone()),
        )
        .route(ApiLink::SendLog.rel_url(), post(frontend_log))
        .route(ApiLink::WSView.rel_url(), get(ws_handler_view))
        .route(ApiLink::SetView.rel_url(), post(notify_view))
        .route(ApiLink::GetView.rel_url(), get(get_view))
        .route(ApiLink::GetNotes.rel_url(), get(get_notes))
        .route(ApiLink::SetNote.rel_url(), post(edit_note))
        .route(ApiLink::WSNote.rel_url(), get(ws_handler_note))
        .route(ApiLink::EnableNotes.rel_url(), post(set_enable))
        .route(ApiLink::GetInkognito.rel_url(), get(get_inkognito))
        .route(ApiLink::GetInkognitoGuest.rel_url(), get(get_inkognito_guest))
        .route(ApiLink::SetInkognito.rel_url(), post(edit_inkognito))
        .route(ApiLink::SetAdminInkognito.rel_url(), post(edit_admin_inkognito))
        .route(ApiLink::SetInkognitoVisible.rel_url(), post(set_visible))
        .route(ApiLink::ShuffleInkognito.rel_url(), post(shuffle))
        .route(ApiLink::WSInkognito.rel_url(), get(ws_handler_inkognito))
        .route(ApiLink::ClearTexts.rel_url(), post(clear_all_texts))
        .fallback_service(get(|req: Request<Body>| async move {
            let res = ServeDir::new(DEFAULT_STATIC_DIR)
                .oneshot(req)
                .await
                .expect("serve dir is infallible");
            let status = res.status();
            match status {
                // If we don't find a file corresponding to the path we serve index.html.
                // If you want to serve a 404 status code instead you can add a route check as shown in
                // https://github.com/rksm/axum-yew-setup/commit/a48abfc8a2947b226cc47cbb3001c8a68a0bb25e
                StatusCode::NOT_FOUND => {
                    let index_path = PathBuf::from(DEFAULT_STATIC_DIR).join("index.html");
                    fs::read_to_string(index_path)
                        .await
                        .map(|index_content| (StatusCode::OK, Html(index_content)).into_response())
                        .unwrap_or_else(|err| {
                            error!("index.html not found: {}", err);
                            (StatusCode::INTERNAL_SERVER_ERROR, "index.html not found")
                                .into_response()
                        })
                }

                // path was found as a file in the static dir
                _ => res.into_response(),
            }
        }))
        .layer(ServiceBuilder::new().layer(TraceLayer::new_for_http()));

    // TODO macOS Firewall
    let sock_addr = SocketAddr::from((
        IpAddr::from_str("0.0.0.0").expect("IP should be correct"),
        // IpAddr::from_str("192.168.42.117").expect("IP should be correct"),
        8080,
    ));

    tracing::info!("listening on http://{}", sock_addr);

    axum::Server::bind(&sock_addr)
        .serve(app.into_make_service())
        .await
        .expect("Server should bind");

    Ok(())
}

async fn frontend_log(log: String) -> impl IntoResponse {
    error!("Frontend Error: {}", log);
    StatusCode::OK
}

async fn clear_all_texts() -> impl IntoResponse {
    crate::notes::clear_all().await;
    crate::inkognito::clear_all().await;
    StatusCode::OK
}
