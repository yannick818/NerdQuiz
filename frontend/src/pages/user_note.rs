use crate::{pages::player_bar::*, prelude::*, ws_handler::WsHandler};
use nq_logic::{
    db_items::*,
    logic::{api_links::*, note::Note},
};
use web_sys::HtmlTextAreaElement;
use yew::{platform::spawn_local, prelude::*};

use super::set_title;

#[derive(Properties, PartialEq, Clone)]
pub struct Props {
    pub name: String,
}

pub struct UserNote {
    name: String,
    player: Option<SavedPlayer>,
    old_input: Option<String>,
    #[allow(dead_code)]
    ws: WsHandler,
}

#[derive(Debug)]
pub enum Msg {
    Refresh(SavedPlayer, String),
    GetSetup,
    NewInput(String),
    DeleteOldInput,
}

impl Component for UserNote {
    type Message = Msg;
    type Properties = Props;

    fn create(ctx: &Context<Self>) -> Self {
        // info!("NoteComp create");
        set_title("Nerdquiz Note");

        ctx.link().send_message(Msg::GetSetup);

        let cb = ctx.link().callback(|_| Msg::GetSetup);

        Self {
            name: ctx.props().name.clone(),
            player: None,
            old_input: None,
            ws: WsHandler::new(ApiLink::WSScore, cb),
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        // info!("NoteComp view");

        let oninput = {
            let cb = ctx.link().callback(Msg::NewInput);
            Callback::from(move |event: InputEvent| {
                if let Some(input) = event.target_dyn_into::<HtmlTextAreaElement>() {
                    // info!("Input: {:#?}", input.value());
                    cb.emit(input.value());
                } else {
                    error!("failed player note input");
                }
            })
        };

        match &self.player {
            Some(player) => {
                let color = player.color.clone();
                let font_color = player.cal_font_color(); 
                let style = format!("flex-grow: 1; max-height: none; background-color: {}; color: {};", color, font_color);
                let textarea = match &self.old_input {
                    Some(old_input) => {
                        ctx.link().send_message(Msg::DeleteOldInput);
                        html! {
                            <textarea class="textarea" {style} {oninput} value={old_input.clone()}></textarea>
                        }
                    }
                    None => {
                        html! {
                            <textarea class="textarea" {style} {oninput}></textarea>
                        }
                    }
                };
                html! {
                    <div style="display: flex; flex-direction: column; height: 100vh">
                        <PlayerBar player={player.clone()} typ={Typ::Note}/>
                        {textarea}
                    </div>
                }
            }
            None => {
                html! {
                    <h3>{format!("loading player {}...", self.name)}</h3>
                }
            }
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        // info!("NoteComp update {:#?}", msg);
        
        match msg {
            Msg::Refresh(player, old_input) => {
                self.player = Some(player);
                self.old_input = Some(old_input);
                true
            }
            Msg::GetSetup => {
                let callback = ctx.link().callback(|msg| -> Self::Message { msg });

                let name = self.name.clone();
                spawn_local(async move {
                    match get_setup(&name).await {
                        Ok((player, note)) => callback.emit(Msg::Refresh(player, note)),
                        Err(err) => {
                            error!("Get Player Error: {err}");
                            // callback.emit(Msg::GetPlayer);
                        }
                    }
                });
                false
            }
            Msg::NewInput(text) => {
                match self.player {
                    Some(ref player) => {
                        let note = Note::new(player.clone() ,text);
                        let cb = ctx.link().callback(|_| Msg::GetSetup);
                        spawn_local(async move {
                            match set_note(note).await {
                                Ok(response) => {
                                    match response.status() {
                                        StatusCode::OK => (),
                                        StatusCode::FORBIDDEN => cb.emit(()),
                                        code => error!("Note set failed: {code}"),
                                    }
                                }
                                Err(err) => error!("Err Edit Note: {err}"),
                            }
                        });
                    }
                    None => {
                        error!("No player to edit note for {}", self.name);
                    }
                }
                false
            }
            Msg::DeleteOldInput => {
                self.old_input = None;
                false
            }
        }
    }
}

async fn get_setup(name: &str) -> Result<(SavedPlayer, String)> {
    let player = get_game()
        .await?
        .ok_or(UIError::General("No game selected".to_string()))?
        .players
        .iter()
        .find(|player| player.name == name)
        .cloned()
        .ok_or(UIError::General(format!("Player {name} not found")))?;

    let old_input = get_notes()
        .await?
        .into_iter()
        .find_map(|(p, note)| if p == player { Some(note) } else { None })
        .unwrap_or_default();

    Ok((player, old_input))
        
}
