use reqwest::Response;
use serde::{Serialize, Deserialize};
use crate::db_items::*;
use super::{note::Note, timestamp::Timestamp, inkognito::{Inkognito, InkognitoData, GuestInkognito, VisibilityUpdate}};
pub use reqwest::Error;
pub use reqwest::StatusCode;

type Result<T> = std::result::Result<T, Error>;

const HTTP: &str = "http://";
const WS: &str = "ws://";
// const URL: &str = "ymac.fritz.box:8080";
const URL: &str = "192.168.42.88:8080";
// const URL: &str = "localhost:8080";
// const URL: &str = "192.168.16.22:8080";
// const URL: &str = "192.168.0.150:8080"; // Dani
// const URL: &str = "192.168.10.38:8080"; // H1

//TODO catch Response errors? Status code not OK is considered a "good" response

#[derive(Deserialize, Serialize, Debug)]
pub struct GameSetup {
    pub games: Vec<SavedGame>,
    pub active_game: Option<SavedGame>,
    pub players: Vec<SavedPlayer>,
    pub sounds: Vec<String>,
    pub avatars: Vec<String>,
}

//API Links
pub enum ApiLink {
    AddTimestamp,
    ClearTimestamps, //Deletes all Timestamps
    GetTimestamp,
    DelTimestamp, //Deletes one Timestamp
    DelTimestampPlayer, //Deletes all Timestamps of one Player
    WSTimestamp,

    WSSetup,
    GetGame,
    SetGame,
    GetSetup,
    ChangeGame,
    ChangePlayer,

    NewPlayer,
    NewGame,

    WSScore,
    GetScores,
    AddScores,
    DelScore,

    SendLog,
    
    WSView,
    SetView,
    GetView,

    GetNotes,
    SetNote,
    WSNote,
    EnableNotes,

    GetInkognito,
    GetInkognitoGuest,
    SetInkognito,
    SetAdminInkognito,
    SetInkognitoVisible,
    ShuffleInkognito,
    WSInkognito,

    ClearTexts,
}

impl ApiLink {

    fn start(&self) -> &'static str {
        match self {
            ApiLink::AddTimestamp => HTTP,
            ApiLink::ClearTimestamps => HTTP,
            ApiLink::GetTimestamp => HTTP,
            ApiLink::DelTimestamp => HTTP,
            ApiLink::DelTimestampPlayer => HTTP,
            ApiLink::WSTimestamp => WS,

            ApiLink::GetScores => HTTP,
            ApiLink::AddScores => HTTP,
            ApiLink::DelScore => HTTP,
            ApiLink::WSScore => WS,

            ApiLink::GetGame => HTTP,
            ApiLink::SetGame => HTTP,
            ApiLink::GetSetup => HTTP,
            ApiLink::WSSetup => WS,
            ApiLink::ChangeGame => HTTP,
            ApiLink::ChangePlayer => HTTP,

            ApiLink::SendLog => HTTP,
            
            ApiLink::WSView => WS,
            ApiLink::SetView => HTTP,
            ApiLink::GetView => HTTP,

            ApiLink::NewPlayer => HTTP,
            ApiLink::NewGame => HTTP,

            ApiLink::GetNotes => HTTP,
            ApiLink::SetNote => HTTP,
            ApiLink::WSNote => WS,
            ApiLink::EnableNotes => HTTP,

            ApiLink::GetInkognito => HTTP,
            ApiLink::GetInkognitoGuest => HTTP,
            ApiLink::SetInkognito => HTTP,
            ApiLink::SetAdminInkognito => HTTP,
            ApiLink::SetInkognitoVisible => HTTP,
            ApiLink::ShuffleInkognito => HTTP,
            ApiLink::WSInkognito => WS,

            ApiLink::ClearTexts => HTTP,
        }
    }

    pub fn rel_url(&self) -> &'static str {
        match self {
            ApiLink::AddTimestamp => "/api/timestamp/add",
            ApiLink::ClearTimestamps => "/api/timestamp/clear",
            ApiLink::GetTimestamp => "/api/timestamp/get",
            ApiLink::DelTimestamp => "/api/timestamp/delete",
            ApiLink::WSTimestamp => "/api/ws/timestamp",
            ApiLink::DelTimestampPlayer => "/api/timestamp/delete-player",

            ApiLink::AddScores => "/api/score/add",
            ApiLink::DelScore => "/api/score/delete",
            ApiLink::WSScore => "/api/ws/score",
            ApiLink::GetScores => "/api/score/get",

            ApiLink::GetGame => "/api/game/get",
            ApiLink::SetGame => "/api/game/set",
            ApiLink::ChangeGame => "/api/game/change",
            ApiLink::GetSetup => "/api/setup/get",
            ApiLink::WSSetup => "/api/ws/setup",
            ApiLink::ChangePlayer => "/api/player/change",

            ApiLink::NewPlayer => "/api/player/new",
            ApiLink::NewGame => "/api/game/new",

            ApiLink::SendLog => "/api/log",

            ApiLink::WSView => "/api/ws/view",
            ApiLink::SetView => "/api/view/set",
            ApiLink::GetView => "/api/view/get",

            ApiLink::GetNotes => "/api/note/get",
            ApiLink::SetNote => "/api/note/set",
            ApiLink::WSNote => "/api/ws/note",
            ApiLink::EnableNotes => "/api/note/enable",

            ApiLink::GetInkognito => "/api/inkognito/get",
            ApiLink::GetInkognitoGuest => "/api/inkognito/get-guest",
            ApiLink::SetInkognito => "/api/inkognito/set",
            ApiLink::SetAdminInkognito => "/api/inkognito/set-admin",
            ApiLink::SetInkognitoVisible => "/api/inkognito/visible",
            ApiLink::ShuffleInkognito => "/api/inkognito/shuffle",
            ApiLink::WSInkognito => "/api/ws/inkognito",

            ApiLink::ClearTexts => "/api/text/clear-all",
        }
    }

    pub fn abs_url(&self) -> String {
        self.start().to_string() + URL + self.rel_url()
    }

}


pub async fn add_timestamp(timestamp: Timestamp) -> Result<Response> {

    reqwest::Client::new()
    .post(ApiLink::AddTimestamp.abs_url())
    .json(&timestamp)
    .send()
    .await

}

pub async fn get_timestamps() -> Result<Vec<Timestamp>> {

    reqwest::get(ApiLink::GetTimestamp.abs_url())
    .await?
    .json::<Vec<Timestamp>>()
    .await

}

pub async fn clear_timings() -> Result<Response> {

    reqwest::Client::new()
    .post(ApiLink::ClearTimestamps.abs_url())
    .send()
    .await

}

pub async fn del_timing(timestamp: Timestamp) -> Result<Response> {

    reqwest::Client::new()
    .post(ApiLink::DelTimestamp.abs_url())
    .json(&timestamp)
    .send()
    .await

}

pub async fn get_game() -> Result<Option<SavedGame>> {

    reqwest::get(ApiLink::GetGame.abs_url())
    .await?
    .json()
    .await

}

pub async fn set_game(game: &SavedGame) -> Result<Response> {
    
        reqwest::Client::new()
        .post(ApiLink::SetGame.abs_url())
        .json(&game)
        .send()
        .await

}

pub async fn get_scores() -> Result<Vec<SavedScore>> {

    reqwest::get(ApiLink::GetScores.abs_url())
    .await?
    .json()
    .await

}

pub async fn add_score(score: Vec<NewScore>) -> Result<Response> {

    reqwest::Client::new()
    .post(ApiLink::AddScores.abs_url())
    .json(&score)
    .send()
    .await

}

pub async fn del_score(score: SavedScore) -> Result<Response> {

    reqwest::Client::new()
    .post(ApiLink::DelScore.abs_url())
    .json(&score)
    .send()
    .await

}

pub async fn send_log(log: String) -> Result<Response> {
    
    reqwest::Client::new()
    .post(ApiLink::SendLog.abs_url())
    .body(log)
    .send()
    .await
}

pub async fn del_timestamp_player(player: String) -> Result<Response> {

    reqwest::Client::new()
    .post(ApiLink::DelTimestampPlayer.abs_url())
    .body(player)
    .send()
    .await

}

pub async fn set_view(view: String) -> Result<Response> {

    reqwest::Client::new()
    .post(ApiLink::SetView.abs_url())
    .body(view)
    .send()
    .await

}

pub async fn get_view() -> Result<Option<String>> {

    reqwest::get(ApiLink::GetView.abs_url())
    .await?
    .json()
    .await
}

pub async fn get_setup() -> Result<GameSetup> {

    reqwest::get(ApiLink::GetSetup.abs_url())
    .await?
    .json()
    .await
}

pub async fn change_game(game: &SavedGame) -> Result<Response> {

    reqwest::Client::new()
    .post(ApiLink::ChangeGame.abs_url())
    .json(game)
    .send()
    .await
}

pub async fn change_player(player: &SavedPlayer) -> Result<Response> {

    reqwest::Client::new()
    .post(ApiLink::ChangePlayer.abs_url())
    .json(player)
    .send()
    .await
}

pub async fn create_new_player() -> Result<Response> {

    reqwest::Client::new()
    .post(ApiLink::NewPlayer.abs_url())
    .send()
    .await
}

pub async fn create_new_game() -> Result<Response> {

    reqwest::Client::new()
    .post(ApiLink::NewGame.abs_url())
    .send()
    .await
}

pub async fn get_notes() -> Result<Vec<(SavedPlayer, String)>> {

    reqwest::get(ApiLink::GetNotes.abs_url())
    .await?
    .json()
    .await
}

pub async fn set_note(note: Note) -> Result<Response> {

    reqwest::Client::new()
    .post(ApiLink::SetNote.abs_url())
    .json(&note)
    .send()
    .await
}

pub async fn enable_notes(enable: bool) -> Result<Response> {

    reqwest::Client::new()
    .post(ApiLink::EnableNotes.abs_url())
    .json(&enable)
    .send()
    .await
}

pub async fn get_inkognito() -> Result<Vec<(Option<SavedPlayer>, InkognitoData)>> {

    reqwest::get(ApiLink::GetInkognito.abs_url())
    .await?
    .json()
    .await
}

pub async fn get_inkognito_guest() -> Result<Vec<GuestInkognito>> {

    reqwest::get(ApiLink::GetInkognitoGuest.abs_url())
    .await?
    .json()
    .await
}

pub async fn set_inkognito(inkognito: Inkognito) -> Result<Response> {

    reqwest::Client::new()
    .post(ApiLink::SetInkognito.abs_url())
    .json(&inkognito)
    .send()
    .await
}

pub async fn set_admin_inkognito(text: String) -> Result<Response> {

    reqwest::Client::new()
    .post(ApiLink::SetAdminInkognito.abs_url())
    .body(text)
    .send()
    .await
}

pub async fn set_inkognito_visible(update: VisibilityUpdate) -> Result<Response> {

    reqwest::Client::new()
    .post(ApiLink::SetInkognitoVisible.abs_url())
    .json(&update)
    .send()
    .await
}

pub async fn shuffle_inkognito() -> Result<Response> {

    reqwest::Client::new()
    .post(ApiLink::ShuffleInkognito.abs_url())
    .send()
    .await
}

pub async fn clear_all_texts() -> Result<Response> {

    reqwest::Client::new()
    .post(ApiLink::ClearTexts.abs_url())
    .send()
    .await
}


