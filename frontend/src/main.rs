use yew::prelude::*;
use yew_router::prelude::*;

mod prelude;
mod link;
use crate::link::Link;
mod pages;
use crate::pages::{buzzer::*, home::*, player_form::*, timings::*, buzzer_queue::*, score_board::*};
mod ws_handler;

fn switch(routes: Link) -> Html {
    match routes {
        Link::Buzzer { name } => {
            html! { <BuzzerComp name={name}/> }
        }
        Link::Timings => html! { <TimingComp /> },
        Link::PlayerForm => html! { <PlayerForm/> },
        Link::BuzzerQueue => html! { <BuzzerQueueComp/> },
        Link::ScoreBoard => html! { <ScoreComp/> },
        _ => html! { <HomeComp/> },
    }
}

#[function_component]
fn App() -> Html {
    html! {
        <BrowserRouter>
            <Switch<Link> render={switch} /> // <- must be child of <BrowserRouter>
        </BrowserRouter>
    }
}

//TODO Ping for disconnect view?

fn main() {
    //TODO Send log to server, also remove printlns and errors not as formated...
    wasm_logger::init(wasm_logger::Config::new(log::Level::Trace));
    console_error_panic_hook::set_once();
    yew::Renderer::<App>::new().render();
}
