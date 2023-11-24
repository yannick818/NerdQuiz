use yew::prelude::*;
use yew_router::prelude::*;

mod prelude;
mod link;
use crate::link::Link;
mod pages;
use crate::pages::{buzzer::*, chooser::*, player_form::*, timings::*, buzzer_queue::*, master_view::*, statistics::*};
mod ws_handler;
mod element;

//TODO try formatter

fn switch(routes: Link) -> Html {
    match routes {
        Link::Buzzer { name } => {
            html! { <BuzzerComp name={name}/> }
        }
        Link::Timings => html! { <TimingComp /> },
        Link::PlayerForm => html! { <PlayerForm/> },
        Link::BuzzerQueue => html! { <BuzzerQueueComp/> },
        Link::ScoreBoard => html! { <ScoreComp/> },
        Link::Statistics => html! { <Statistics/> },
        Link::Home | Link::Nerdquiz => html! { <HomeComp/> },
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

fn main() {
    console_log::init_with_level(log::Level::Trace).expect("Failed to initialize logging");
    std::panic::set_hook(Box::new(prelude::hook));
    yew::set_custom_panic_hook(Box::new(prelude::hook));
    yew::Renderer::<App>::new().render();
}
