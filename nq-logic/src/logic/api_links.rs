
const HTTP: &str = "http://";
const WS: &str = "ws://";
const URL: &str = "ymac.fritz.box:8080";
// pub const URL: &str = "192.168.42.117:8080";

//API Links
pub enum ApiLinks {
    AddTimestamp,
    ClearTimestamps, //Deletes all Timestamps
    GetTimestamp,
    DelTimestamp, //Deletes one Timestamp
    WebSocket,
}

impl ApiLinks {

    fn start(&self) -> &'static str {
        match self {
            ApiLinks::AddTimestamp => HTTP,
            ApiLinks::ClearTimestamps => HTTP,
            ApiLinks::GetTimestamp => HTTP,
            ApiLinks::DelTimestamp => HTTP,
            ApiLinks::WebSocket => WS,
        }
    }

    pub fn rel_url(&self) -> &'static str {
        match self {
            ApiLinks::AddTimestamp => "/api/timestamp/add",
            ApiLinks::ClearTimestamps => "/api/timestamp/clear",
            ApiLinks::GetTimestamp => "/api/timestamp/get",
            ApiLinks::DelTimestamp => "/api/timestamp/delete",
            ApiLinks::WebSocket => "/api/ws",
        }
    }

    pub fn abs_url(&self) -> String {
        self.start().to_string() + URL + self.rel_url()
    }

}

