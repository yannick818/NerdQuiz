use reqwest::Response;
use crate::db::Player;

use super::timestamp::Timestamp;

type Result<T> = std::result::Result<T, reqwest::Error>;

const HTTP: &str = "http://";
const WS: &str = "ws://";
const URL: &str = "ymac.fritz.box:8080";
// pub const URL: &str = "192.168.42.117:8080";

//API Links
pub enum ApiLink {
    AddTimestamp,
    ClearTimestamps, //Deletes all Timestamps
    GetTimestamp,
    DelTimestamp, //Deletes one Timestamp
    WebSocket,
}

impl ApiLink {

    fn start(&self) -> &'static str {
        match self {
            ApiLink::AddTimestamp => HTTP,
            ApiLink::ClearTimestamps => HTTP,
            ApiLink::GetTimestamp => HTTP,
            ApiLink::DelTimestamp => HTTP,
            ApiLink::WebSocket => WS,
        }
    }

    pub fn rel_url(&self) -> &'static str {
        match self {
            ApiLink::AddTimestamp => "/api/timestamp/add",
            ApiLink::ClearTimestamps => "/api/timestamp/clear",
            ApiLink::GetTimestamp => "/api/timestamp/get",
            ApiLink::DelTimestamp => "/api/timestamp/delete",
            ApiLink::WebSocket => "/api/ws",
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

pub async fn get_players() -> Result<Vec<Player>> {
    todo!("impl get Players")
}

pub async fn get_player(name: &str) -> Result<Player> {
    todo!("impl get Player")
}






