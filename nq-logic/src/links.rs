
const HTTP: &'static str = "http://";
const WS: &'static str = "ws://";
const URL: &'static str = "ymac.fritz.box:8080";
// pub const URL: &str = "192.168.42.117:8080";

//API Links
pub enum Links {
    AddTimestamp,
    ClearTimestamps, //Deletes all Timestamps
    GetTimestamp,
    DelTimestamp, //Deletes one Timestamp
    WebSocket,
}

impl Links {

    fn start(&self) -> &'static str {
        match self {
            Links::AddTimestamp => HTTP,
            Links::ClearTimestamps => HTTP,
            Links::GetTimestamp => HTTP,
            Links::DelTimestamp => HTTP,
            Links::WebSocket => WS,
        }
    }

    pub fn rel_url(&self) -> &'static str {
        match self {
            Links::AddTimestamp => "/api/timestamp/add",
            Links::ClearTimestamps => "/api/timestamp/clear",
            Links::GetTimestamp => "/api/timestamp/get",
            Links::DelTimestamp => "/api/timestamp/delete",
            Links::WebSocket => "/api/ws",
        }
    }

    pub fn abs_url(&self) -> String {
        self.start().to_string() + URL + &self.rel_url()
    }

}

