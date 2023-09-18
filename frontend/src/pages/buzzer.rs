
use js_sys::{self, Date};
use web_sys::console;
use yew::prelude::*;
use wasm_bindgen::prelude::*;

#[derive(Properties, PartialEq, Clone)]
pub struct Props {
    pub name: String,
    pub color: String,
}

#[function_component]
pub fn BuzzerComp(probs: &Props) -> Html {
    let probs: Props = probs.clone();
    let onmousedown = Callback::from(move |_| {

        // JavaScript-Code, um den Zeitstempel zu generieren
        let timestamp = js_sys::Date::new_0().to_iso_string();
  
        // Zeitstempel in der Konsole ausgeben
        // console::log_1(&timestamp.to_time_string());
        console::log_2(&JsValue::from_str(probs.name.as_str()), &timestamp);
        // console::log_1(&timestamp.to_date_string());
        // console::log_1(&timestamp.to_string());
        // console::log_1(&timestamp.to_utc_string());
        
    });

    html! {
        <button 
            {onmousedown}
            style="width: 100%; height: 100vh; background-color: red; color: white;"
        >{ "" }</button>
    }

    
}

fn send(date: Date) {

}