use js_sys;
use nq_logic::*;
use nq_logic::timestamp::Timestamp;
use wasm_bindgen::prelude::*;
use web_sys::console;
use yew::prelude::*;
use wasm_bindgen_futures::spawn_local;

#[derive(Properties, PartialEq, Clone)]
pub struct Props {
    pub name: String,
}

#[function_component]
pub fn BuzzerComp(probs: &Props) -> Html {
    let player: Player = probs.name.as_str().parse().unwrap();
    let name = player.name();

    let onmousedown = Callback::from(move |_| {
        let timestamp = js_sys::Date::new_0();

        let _ = send(&timestamp, name.to_string());
        // Zeitstempel in der Konsole ausgeben
        // console::log_1(&timestamp.to_time_string());
        console::log_2(&JsValue::from_str(name), &timestamp.to_iso_string());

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

fn send(date: &js_sys::Date, name: String) -> Result<(),String> {
    // let name = name.clone();
    let timestamp = date.to_iso_string().as_string().ok_or("kein Zeitstempel")?;

    let timestamp = Timestamp{
        name: name.clone(), 
        timestamp: timestamp
     };
    spawn_local(async move {

        let client = reqwest::Client::new();
        let res = client
        .post("http://192.168.42.117:8080/api/timestamp/add")
        .json(&timestamp)
        .send()
        .await;

        let log = JsValue::from_str(format!("{:?}", res).as_str());
        console::log_1(&log);
    });

    Result::Ok(())
}
