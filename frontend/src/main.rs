// use gloo_net::http::Request;
// use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_router::prelude::*;

mod link;
use crate::link::Link;
mod pages;
use crate::pages::{buzzer::*, home::*, player_form::*, timings::*, buzzer_queue::*};

fn switch(routes: Link) -> Html {
    match routes {
        Link::Buzzer { name } => {
            html! { <BuzzerComp name={name}/> }
        }
        Link::Timings => html! { <TimingComp /> },
        Link::PlayerForm => html! { <PlayerForm/> },
        Link::BuzzerQueue => html! { <BuzzerQueueComp/> },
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

//TODO Flex layout?
//TODO Ping for disconnect view?
//TODO Trunk all in one build? or no Trunk -> watch?
//TODO Tokio in frontend

fn main() {
    wasm_logger::init(wasm_logger::Config::new(log::Level::Trace));
    console_error_panic_hook::set_once();
    yew::Renderer::<App>::new().render();
}
