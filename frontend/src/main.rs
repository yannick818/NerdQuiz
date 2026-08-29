use pages::game_setup::SetupComp;
use pages::note_view::NotesComp;
use yew::prelude::*;
use yew_router::prelude::*;

mod prelude;
mod link;
use crate::link::Link;
mod pages;
use crate::pages::{buzzer::*, user_note::*, user_inkognito::*, home::*, player_form::*, buzzer_queue::*, admin_view::*, statistics::*, guest_view::*};
mod ws_handler;
mod element;

fn switch(routes: Link) -> Html {
    match routes {
        Link::Buzzer { name } => {
            html! { <BuzzerComp name={name}/> }
        }
        Link::Note { name } => {
            html! { <UserNote name={name}/> }
        }
        Link::Inkognito { name } => {
            html! { <UserInkognito name={name}/> }
        }
        Link::PlayerForm => html! { <PlayerForm/> },
        Link::BuzzerQueue => html! { <BuzzerQueueComp/> },
        Link::Notes => html! { <NotesComp/> },
        Link::AdminBoard => html! { <AdminComp/> },
        Link::Statistics => html! { <Statistics/> },
        Link::GuestView => html! { <GuestComp/> },
        Link::GameSetup => html! { <SetupComp/> },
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
