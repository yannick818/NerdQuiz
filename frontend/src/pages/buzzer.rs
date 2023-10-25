use nq_logic::prelude::*;
use nq_logic::logic::{
    player::Player,
    timestamp::Timestamp,
    api_links::ApiLinks
};
use js_sys;
use web_sys::console;
use yew::prelude::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;

#[derive(Properties, PartialEq, Clone)]
pub struct Props {
    pub name: String,
}

#[function_component]
pub fn BuzzerComp(probs: &Props) -> Html {
    let player: Player = probs.name.as_str().parse().unwrap();
    let color = player.color();

    let onmousedown = Callback::from(move |_| {
        let timestamp = js_sys::Date::new_0();

        play_audio(&player);
        vibrate();

        console::log_2(&JsValue::from_str(player.name()), &timestamp.to_iso_string());
        match send(timestamp, &player) {
            Ok(_) => console::log_1(&JsValue::from_str("Send Timestamp: OK")),
            Err(err) => console::log_1(&JsValue::from_str(format!("Send Timestamp: {:?}", err).as_str())),
        }

    });

    let style: String = String::new()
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

        let client = reqwest::Client::new();
        let res = client
        .post(ApiLinks::AddTimestamp.abs_url())
        .json(&timestamp)
        .send()
        .await;

        let log = JsValue::from_str(format!("Send Timestamp: {:?}", res).as_str());
        console::log_1(&log);
    });

    Result::Ok(())
}

fn play_audio(player: &Player) {
    let audio = web_sys::HtmlAudioElement::new_with_src(player.sound()).unwrap();
    let res = audio.play();
    console::log_1(&JsValue::from_str(format!("Play Audio: {:?}", res).as_str()));
    match res {
        Ok(promise) => {
            let on_fulfill = Closure::wrap(Box::new(move |result| {
                // Log the result of the promise
                console::log_2(&JsValue::from_str("Audio OK: "), &result);
            }) as Box<dyn FnMut(JsValue)>);
        
            let _ = promise.then(&on_fulfill);
            on_fulfill.forget();

        },
        Err(err) => console::log_2(&JsValue::from_str("Audio Error: "),&err),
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
                console::log_1(&JsValue::from_str(format!("Vibration: {:?}", vibration).as_str()));
            }
        },
        None => console::log_1(&JsValue::from_str("No Window Error")),
    }
}
