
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

