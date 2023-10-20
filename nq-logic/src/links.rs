
pub const URL: &str = "http://ymac.fritz.box:8080";
// pub const URL: &str = "http://192.168.42.117:8080";

//API Links
pub enum Links {
    AddTimestamp,
    ClearTimestamps, //Deletes all Timestamps
    GetTimestamp,
    DelTimestamp //Deletes one Timestamp

}

impl Links {

    pub fn rel_url(&self) -> &str {
        match self {
            Links::AddTimestamp => "/api/timestamp/add",
            Links::ClearTimestamps => "/api/timestamp/clear",
            Links::GetTimestamp => "/api/timestamp/get",
            Links::DelTimestamp => "/api/timestamp/delete",
        }
    }

    pub fn abs_url(&self) -> String {
        URL.to_string() + &self.rel_url()
    }
}

