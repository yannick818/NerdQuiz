use crate::prelude::*;
use nq_logic::logic::{
    player::*,
    timestamp::Timestamp,
    api_links::*
};
use yew::{prelude::*, platform::spawn_local};
use web_sys::WebSocket;
use wasm_bindgen::{
    closure::Closure,
    JsCast
};

pub struct BuzzerQueueComp {
    timestamps: Vec<Timestamp>,
    ws: WebSocket
}

pub enum Msg {
    Refresh(Vec<Timestamp>),
    UpdateTable,
}

impl Component for BuzzerQueueComp { 
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        ctx.link().send_message(Msg::UpdateTable);
        let comp = BuzzerQueueComp {  
            timestamps: vec![
                Timestamp::new(Player::Mark, "1".to_string()),
                Timestamp::new(Player::Donnie, "2".to_string()),
                Timestamp::new(Player::Daniel, "3".to_string()),
                Timestamp::new(Player::Lelleck, "4".to_string())], 
            ws: WebSocket::new(ApiLink::WebSocket.abs_url().as_str()).unwrap() 
        };

        let update_cb = ctx.link().callback(|msg: Msg| msg);

        let on_message = Closure::wrap(Box::new(move |event: web_sys::MessageEvent| {
            let data = event.data();
            log(&format!("WS Log: {data:?}"));
            update_cb.emit(Msg::UpdateTable);

        }) as Box<dyn FnMut(_)>);

        comp.ws.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
        on_message.forget();
        comp
        
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::Refresh(new_vec) => {
                self.timestamps = new_vec;
                true
            }
            Msg::UpdateTable => {

                let callback = ctx.link().callback(|new_data| -> Self::Message { 
                    Self::Message::Refresh(new_data)
                });

                spawn_local(async move {
                    match get_timestamps().await {
                        Ok(vec) => callback.emit(vec),
                        Err(err) => log(&format!("Get Timestamps: {err:?}")),
                    };
                });
                false
            }

        }
    }


    fn view(&self, _ctx: &Context<Self>) -> Html {
        

        let first = self.timestamps.first().map_or(
            html! {
                <div 
                    class="person active"
                    style="background-color: #000; color: white">{"Buzzerfrage!"}</div>
            },
            |ts| {
                let player = &ts.player;
                let style = 
                    "background-color: ".to_string() + player.color() + "; " +
                    "color: white;";

                html! {
                    <div class="person active" {style}>{player.name()}</div>
                }
            });

        let mut rest = Option::None;
        if self.timestamps.len() > 1 {
            rest = Option::Some(self.timestamps[1..].iter().map(move |ts| {
                
                let player = &ts.player;
                let style = 
                    "background-color: ".to_string() + player.color() + "; " +
                    "color: white;";

                html! {
                    <div class="person" {style}>{player.name()}</div>
                }
            } ).collect::<Html>());
        }


        html! {
            <div class="queue">
            { first }
            { rest.unwrap_or(html!{<div></div>}) }
            </div>
        }
    }


}


