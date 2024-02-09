

use crate::{
    prelude::*, 
    ws_handler::WsHandler, 
};
use nq_logic::{db_items::SavedPlayer, logic::api_links::{get_notes, ApiLink}};
use yew::{
    prelude::*, 
    platform::spawn_local
};

pub struct NotesComp {
    notes: Vec<(SavedPlayer, String)>,
    #[allow(dead_code)]
    ws: WsHandler
}

pub enum Msg {
    Refresh(Vec<(SavedPlayer, String)>),
    UpdateNotes,
}

//TODO how to reveala answeres?

impl Component for NotesComp { 
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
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
            <div>
                {
                    for self.notes.iter().map(|(player, note)| {
                        let style = format!("background-color: {}; color: white;", player.color);
                        html! {
                            <div {style}>
                                {note}
                            </div>
                        }
                    })
                }
            </div>
        }

    }


}


