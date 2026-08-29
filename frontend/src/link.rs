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
    #[at("/nerdquiz/note/:name")]
    Note { name: String },
    #[at("/nerdquiz/inkognito/:name")]
    Inkognito { name: String },
    #[at("/nerdquiz/playerForm")]
    PlayerForm,
    #[at("/nerdquiz/timings")]
    BuzzerQueue,
    #[at("/nerdquiz/notes")]
    Notes,
    #[at("/nerdquiz/scoreboard")]
    AdminBoard,
    #[at("/nerdquiz/statistics")]
    Statistics,
    #[at("/nerdquiz/guest")]
    GuestView,
    #[at("/nerdquiz/setup")]
    GameSetup,
}

impl Link {
    pub fn route(&self) -> String {
        self.to_path()
    }
}
