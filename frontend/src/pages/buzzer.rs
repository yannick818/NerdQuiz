use crate::prelude::*;
use nq_logic::prelude::*;
use nq_logic::logic::{
    player::*,
    timestamp::Timestamp,
    api_links::*
};
use js_sys;
use yew::{prelude::*, platform::spawn_local};
use wasm_bindgen::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct Props {
    pub name: String,
}
//TODO display name
#[function_component]
pub fn BuzzerComp(probs: &Props) -> Html {
    let player = Player::from_str(&probs.name).unwrap_or(Player::Lelleck);
    let color = player.color();

    let onmousedown = Callback::from(move |_| {
        let timestamp = js_sys::Date::new_0();
        let print_ts = timestamp.to_iso_string();

        play_audio(&player);
        vibrate();

        match send(timestamp, &player) {
            Ok(_) => log(&format!("Send Timestamp: {print_ts:?}")),
            Err(err) => log(&format!("Send Timestamp: {err:?}")),
        };

    });

    let style = String::new()
        + "width: 100%; height: 100vh; background-color: "
        + color
        + "; color: white;";

    html! {
        <button
            {onmousedown}
            {style}
        >{ "" }</button>
    }
}

fn send(date: js_sys::Date, player: &Player) -> Result<()> {
    let timestamp = date.to_iso_string().as_string()
        .ok_or(NqError::Logic("No Timestamp".to_string()))?;

    let timestamp = Timestamp::new(player.clone(), timestamp);
    spawn_local(async move {

        match add_timestamp(timestamp).await {
            Ok(_) => (),
            Err(err) =>log(&format!("Err Timestamp: {err:?}")),
        }

    });

    Result::Ok(())
}

fn play_audio(player: &Player) {
    let audio = web_sys::HtmlAudioElement::new_with_src(player.sound()).unwrap();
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
