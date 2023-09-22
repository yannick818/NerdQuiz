use js_sys;
use nq_logic::*;
use wasm_bindgen::prelude::*;
use web_sys::console;
use yew::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct Props {
    pub name: String,
}

#[function_component]
pub fn BuzzerComp(probs: &Props) -> Html {
    let player: Player = probs.name.as_str().parse().unwrap();
    let name = player.name();
    let onmousedown = Callback::from(move |_| {
        // JavaScript-Code, um den Zeitstempel zu generieren
        let timestamp = js_sys::Date::new_0().to_iso_string();

        // Zeitstempel in der Konsole ausgeben
        // console::log_1(&timestamp.to_time_string());
        console::log_2(&JsValue::from_str(name), &timestamp);
        // console::log_1(&timestamp.to_date_string());
        // console::log_1(&timestamp.to_string());
        // console::log_1(&timestamp.to_utc_string());
    });

    let color = player.color();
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
