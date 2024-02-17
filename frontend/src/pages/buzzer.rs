use crate::{
    prelude::*,
    ws_handler::WsHandler,
    create_icon,
    pages::player_bar::*,
};
use nq_logic::{
    logic::{
        timestamp::Timestamp,
        api_links::*
    }, 
    db_items::*
};
use yew::{prelude::*, platform::spawn_local};
use wasm_bindgen::prelude::*;

use super::set_title;

#[derive(Properties, PartialEq, Clone)]
pub struct Props {
    pub name: String,
}

pub struct BuzzerComp {
    name: String,
    player: Option<SavedPlayer>,
    #[allow(dead_code)]
    ws: WsHandler
}

pub enum Msg {
    Refresh(SavedPlayer),
    DeleteTimestamp,
    GetPlayer,
}

impl Component for BuzzerComp {
    type Message = Msg;
    type Properties = Props;

    fn create(ctx: &Context<Self>) -> Self {
        set_title("Nerdquiz Buzzer");

        ctx.link().send_message(Msg::GetPlayer);
        let cb = ctx.link().callback(|_| Msg::GetPlayer);

        Self {
            name: ctx.props().name.clone(),
            player: None,
            ws: WsHandler::new(ApiLink::WSScore, cb)
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        
        match &self.player {
            Some(player) => {
                let timestamp_player = player.clone();
                let onmousedown = Callback::from(move |_| {
                    let timestamp = js_sys::Date::new_0();
                    let print_ts = timestamp.to_iso_string();
        
                    let path = format!("audio/{}", &timestamp_player.sound);
                    spawn_local(async move {
                        play_audio(&path);
                    });
        
                    match send(timestamp, &timestamp_player) {
                        Ok(_) => info!("Send Timestamp: {print_ts:?}"),
                        Err(err) => error!("Send Timestamp: {err}"),
                    };
        
                });

                let player = player.clone();
                let color = &player.color;
                let font_color = player.cal_font_color();
                let delete_style = format!("display: flex; color: {}; flex-direction: row; justify-content: space-around; background-color: {}", font_color, color);
                let buzzer_style = format!("background-color: {}; flex-grow: 1; border-radius: 15px", color);

                let on_delete = ctx.link().callback(|_| Msg::DeleteTimestamp);
        
                html! {
                    <div style="display: flex; flex-direction: column; height: 100vh">
                        <PlayerBar player={player} typ={Typ::Buzzer} />
                        //TODO delete feedback maybe with a message
                        <div style={delete_style}> 
                            {create_icon!("icons/delete.svg", "Delete", None, on_delete)}
                        </div>
                        <button {onmousedown} style={buzzer_style}></button>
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
        match msg {
            Msg::Refresh(player) => {
                self.player = Option::Some(player);
                true
            }
            Msg::GetPlayer => {

                let callback = ctx.link().callback(|msg| -> Self::Message { 
                    msg
                });

                let name = self.name.clone();
                spawn_local(async move {
                    match get_player(&name).await {
                        Ok(player) => callback.emit(Msg::Refresh(player)),
                        Err(err) => {
                            error!("Get Player Error: {err}");
                            // callback.emit(Msg::GetPlayer);
                        }
                    }
                });
                false
            }
            Msg::DeleteTimestamp => {
                if let Some(player) = self.player.clone() {
                    let name = player.name;
                    spawn_local(async move {
                        match del_timestamp_player(name).await {
                            Ok(_) => (),
                            Err(err) => error!("Err Delete Timestamp: {err}"),
                        }
                    });
                }
                false
            }
        }
    }
}

fn send(date: js_sys::Date, player: &SavedPlayer) -> Result<()> {
    let timestamp = date.to_iso_string().as_string()
        .ok_or(UIError::General("No Timestamp".to_string()))?;

    let timestamp = Timestamp::new(player.clone(), timestamp);
    spawn_local(async move {

        match add_timestamp(timestamp).await {
            Ok(_) => (),
            Err(err) =>error!("Err Send Timestamp: {err}"),
        }

    });

    Result::Ok(())
}

fn play_audio(sound: &str) {
    let audio = web_sys::HtmlAudioElement::new_with_src(sound).unwrap();
    let res = audio.play();
    match res {
        Ok(promise) => {
            let on_fulfill = Closure::wrap(Box::new(move |result| {
                // Log the result of the promise
                info!("Audio OK: {result:?}");
            }) as Box<dyn FnMut(JsValue)>);
        
            let _ = promise.then(&on_fulfill);
            on_fulfill.forget();

        },
        Err(err) => error!("Audio Error: {err:?}"),
    }
}

#[allow(dead_code)]
fn vibrate() {
    let res = web_sys::window();
    match res {
        Some(window) => {
            let navigator = window.navigator();
            // ios safari does not support vibrate
            let can_vibrate = navigator.has_own_property(&JsValue::from_str("vibrate"));
            if can_vibrate {
                let vibration = navigator.vibrate_with_duration(1000);
                info!("Vibration: {}", vibration);
            }
        },
        None => error!("No Window"),
    }
}

async fn get_player(name: &str) -> Result<SavedPlayer> {
    get_game().await?
    .ok_or(UIError::General("No game selected".to_string()))?
    .players.iter()
    .find(|player| player.name == name)
    .cloned()
    .ok_or(UIError::General(format!("Player {name} not found")))
}
