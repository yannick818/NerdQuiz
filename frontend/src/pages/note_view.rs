

use crate::{
    prelude::*, 
    ws_handler::WsHandler, 
};
use nq_logic::{db_items::SavedPlayer, logic::api_links::{get_notes, ApiLink}};
use yew::{
    prelude::*, 
    platform::spawn_local
};

use super::set_title;

//TODO use a pin to keep notes secret. And use a secret in the url.

pub struct NotesComp {
    notes: Vec<(SavedPlayer, String)>,
    #[allow(dead_code)]
    ws: WsHandler
}

pub enum Msg {
    Refresh(Vec<(SavedPlayer, String)>),
    UpdateNotes,
}

impl Component for NotesComp { 
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        set_title("Nerdquiz Notes");

        ctx.link().send_message(Msg::UpdateNotes);
        let ws_callback = ctx.link().callback(|_| Msg::UpdateNotes);

        Self {  
            notes: Vec::new(), 
            ws: WsHandler::new(ApiLink::WSNote, ws_callback)
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::Refresh(new_map) => {
                self.notes = new_map;
                true
            }
            Msg::UpdateNotes => {

                let callback = ctx.link().callback(|new_data| -> Self::Message { 
                    Self::Message::Refresh(new_data)
                });

                spawn_local(async move {
                    match get_notes().await {
                        Ok(map) => callback.emit(map),
                        Err(err) => error!("Get Notes: {}", err),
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
                    for self.notes.iter().map(|(p, n)| note_view(p, n)) 
                }
            </div>
        }
    }

}

fn note_view(player: &SavedPlayer, note: &str) -> Html {
    let text_color = player.cal_font_color();
    let parent_style = format!("background-color: {}; flex-grow: 1", player.color);
    let color_style = format!("font-size: 1.5rem; background-color: {}; color: {};", player.color, text_color);
    let title_style = format!("color: {}", text_color);
    html! {
        <div style={parent_style}>
            <h2 class="title is-2" style={title_style}>
                {player.name.clone()}
            </h2>
            <pre style={color_style}>
                {note}
            </pre>
        </div>
    }
}


