use crate::{prelude::*, ws_handler::WsHandler};
use nq_logic::logic::{api_links::*, inkognito::GuestInkognito};

use yew::{prelude::*, platform::spawn_local};

use super::set_title;

pub struct InkognitoComp {
    entries: Vec<GuestInkognito>,
    #[allow(dead_code)]
    ws: WsHandler
}

pub enum Msg {
    Refresh(Vec<GuestInkognito>),
    UpdateEntries,
}

impl Component for InkognitoComp {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        set_title("Nerdquiz Inkognito");
        ctx.link().send_message(Msg::UpdateEntries);
        let ws_callback = ctx.link().callback(|_| Msg::UpdateEntries);

        Self {
            entries: Vec::new(),
            ws: WsHandler::new(ApiLink::WSInkognito, ws_callback)
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::Refresh(entries) => {
                self.entries = entries;
                true
            }
            Msg::UpdateEntries => {
                let callback = ctx.link().callback(Msg::Refresh);
                spawn_local(async move {
                    match get_inkognito_guest().await {
                        Ok(entries) => callback.emit(entries),
                        Err(err) => error!("Get Inkognito: {}", err),
                    };
                });
                false
            }
        }
    }

    fn view(&self, _ctx: &Context<Self>) -> Html {
        html! {
            <div style="display: flex; flex-direction: row; flex-wrap: wrap; height: 100vh; width: 100vw">
                {
                    for self.entries.iter().map(entry_view)
                }
            </div>
        }
    }
}

// anonymized: only the shuffled number is shown, never a player name/color
fn entry_view(entry: &GuestInkognito) -> Html {
    let parent_style = "background-color: black; flex-grow: 1";
    let text_style = "font-size: 2rem; background-color: black; color: white;";

    html! {
        <div style={parent_style}>
            <h2 class="title is-2" style="color: white">
                {format!("#{}", entry.number)}
            </h2>
            <pre style={text_style}>
                {&entry.text}
            </pre>
        </div>
    }
}
