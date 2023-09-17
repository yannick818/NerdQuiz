
use js_sys;
use web_sys::console;
use yew::prelude::*;

#[function_component]
pub fn BuzzerComp() -> Html {

    let onmousedown = Callback::from(move |_| {

        // JavaScript-Code, um den Zeitstempel zu generieren
        let timestamp = js_sys::Date::new_0();
                
        // Zeitstempel in der Konsole ausgeben
        console::log_1(&timestamp.to_time_string());
        console::log_1(&timestamp.to_iso_string());
        console::log_1(&timestamp.to_date_string());
        console::log_1(&timestamp.to_string());
        console::log_1(&timestamp.to_utc_string());
        
    });

    html! {
        <button 
            {onmousedown}
            style="width: 100%; height: 100vh; background-color: red; color: white;"
        >{ "" }</button>
    }

    
}