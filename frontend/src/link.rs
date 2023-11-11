use yew_router::prelude::*;

#[derive(Clone, Routable, PartialEq)]
pub enum Link {
    #[not_found]
    #[at("/")]
    Home,
    #[at("/nerdquiz")]
    Nerdquiz,
    #[at("/nerdquiz/buzzer/:name")]
    Buzzer { name: String },
    #[at("/nerdquiz/playerForm")]
    PlayerForm,
    #[at("/nerdquiz/timings")]
    Timings,
    #[at("/nerdquiz/buzzerqueue")]
    BuzzerQueue,
    #[at("/nerdquiz/scoreboard")]
    ScoreBoard,
    #[at("/nerdquiz/statistics")]
    Statistics,
}

impl Link {
    pub fn route(&self) -> String {
        self.to_path()
    }
}
