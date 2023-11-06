use crate::{
    prelude::*,
    ws_handler::WsHandler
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

#[derive(Properties, PartialEq, Clone)]
pub struct Props {
    pub name: String,
}

pub struct BuzzerComp {
    name: String,
    player: Option<ActivePlayer>,
    #[allow(dead_code)]
    ws: WsHandler
}

pub enum Msg {
    Refresh(ActivePlayer),
    GetPlayer,
}

impl Component for BuzzerComp {
    type Message = Msg;
    type Properties = Props;

    fn create(ctx: &Context<Self>) -> Self {
        ctx.link().send_message(Msg::GetPlayer);
        let cb = ctx.link().callback(|_| Msg::GetPlayer);

        Self {
            name: ctx.props().name.clone(),
            player: None,
            ws: WsHandler::new(ApiLink::WSScore, cb)
        }
    }

    fn view(&self, _: &Context<Self>) -> Html {

        match &self.player {
            Some(player) => {
                let player = player.clone();
                let name = player.name.clone();
                let color = player.color.clone();
                let onmousedown = Callback::from(move |_| {
                    let timestamp = js_sys::Date::new_0();
                    let print_ts = timestamp.to_iso_string();
        
                    play_audio(&player.sound);
                    vibrate();
        
                    match send(timestamp, &player) {
                        Ok(_) => log(&format!("Send Timestamp: {print_ts:?}")),
                        Err(err) => log(&format!("Send Timestamp: {err:?}")),
                    };
        
                });
        
                let style = format!("
                    width: 100%; 
                    height: 100vh; 
                    background-color: {}; 
                    color: white;
                    display: flex;
                    font-size: 2rem;", 
                    color);
        
                html! {
                    <button
                        {onmousedown}
                        {style}
                    >{ name }</button>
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
                            log(&format!("Get Player Error: {err:?}"));
                            callback.emit(Msg::GetPlayer);
                        }
                    }
                });

                false
            }
        }
    }
}

fn send(date: js_sys::Date, player: &ActivePlayer) -> Result<()> {
    let timestamp = date.to_iso_string().as_string()
        .ok_or(UIError::General("No Timestamp".to_string()))?;

    let timestamp = Timestamp::new(player.clone(), timestamp);
    spawn_local(async move {

        match add_timestamp(timestamp).await {
            Ok(_) => (),
            Err(err) =>log(&format!("Err Timestamp: {err:?}")),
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
                log(&format!("Audio OK: {result:?}"));
            }) as Box<dyn FnMut(JsValue)>);
        
            let _ = promise.then(&on_fulfill);
            on_fulfill.forget();

        },
        Err(err) => log(&format!("Audio Error: {err:?}")),
    }
}

fn vibrate() {
    let res = web_sys::window();
    match res {
        Some(window) => {
            let navigator = window.navigator();
            // ios safari does not support vibrate
            let can_vibrate = navigator.has_own_property(&JsValue::from_str("vibrate"));
            if can_vibrate {
                let vibration = navigator.vibrate_with_duration(1000);
                log(&format!("Vibration: {vibration}"));
            }
        },
        None => log("Window Error"),
    }
}

async fn get_player(name: &str) -> Result<ActivePlayer> {
    get_game().await?
    .ok_or(UIError::General("No game selected".to_string()))?
    .players.iter()
    .find(|player| player.name == name)
    .cloned()
    .ok_or(UIError::General(format!("Player {name} not found")))
}
