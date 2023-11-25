use nq_logic::logic::api_links::ApiLink;
use wasm_bindgen::prelude::Closure;
use web_sys::WebSocket;
use wasm_bindgen::JsCast;
use yew::Callback;
use crate::prelude::*;

pub struct WsHandler {
    #[allow(dead_code)]
    ws: WebSocket
}

impl WsHandler {
    pub fn new(link: ApiLink, callback: Callback<Option<String>>) -> Self {
        let ws: WebSocket = WebSocket::new(&link.abs_url()).expect("Websocket not opened");

        let on_message = Closure::wrap(Box::new(move |event: web_sys::MessageEvent| {
            let data = event.data();
            info!("WS Log: {data:?}");
            callback.emit(data.as_string());

        }) as Box<dyn FnMut(_)>);

        ws.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
        on_message.forget();

        Self { ws }
    }

}