use nq_logic::logic::{
    timestamp::Timestamp,
    api_links::ApiLinks,
};
use wasm_bindgen::JsCast;
use yew::{prelude::*, platform};
use reqwest;
use crate::pages::background::*;
use web_sys::{
    WebSocket, console
};
use wasm_bindgen::{
    closure::Closure,
    JsValue
};

pub struct TimingComp {
    timestamps: Vec<Timestamp>,
    ws: WebSocket
}

pub enum Msg {
    Refresh(Vec<Timestamp>),
    Delete(Timestamp),
    UpdateTable,
    Clear,
}

impl Component for TimingComp { 
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        ctx.link().send_message(Msg::UpdateTable);
        let comp = TimingComp {  
            timestamps: Vec::new(), 
            ws: WebSocket::new(ApiLinks::WebSocket.abs_url().as_str()).unwrap() 
        };

        let update_cb = ctx.link().callback(|msg: Msg| msg);

        let on_message = Closure::wrap(Box::new(move |event: web_sys::MessageEvent| {
            let data = event.data();
            console::log_2(&JsValue::from_str("WS Log: "), &data);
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
            Msg::Clear => {
                let callback = ctx.link().callback(|_| -> Self::Message { 
                    Self::Message::UpdateTable
                });

                let task = async move {

                    clear_timings().await;
                    callback.emit(())
                };

                platform::spawn_local(task);
                false
            }
            Msg::UpdateTable => {

                let callback = ctx.link().callback(|new_data| -> Self::Message { 
                    Self::Message::Refresh(new_data)
                });

                let task = async move {

                    let data = get_timings().await;
                    callback.emit(data)
                };

                platform::spawn_local(task);
                false
            }
            Msg::Delete(timestamp) => {
                let callback = ctx.link().callback(|_| -> Self::Message { 
                    Self::Message::UpdateTable
                });

                let task = async move {

                    del_timing(timestamp).await;
                    callback.emit(())
                };

                platform::spawn_local(task);
                false
            }
        }
    }


    fn view(&self, ctx: &Context<Self>) -> Html {
        
        let callback = ctx.link().callback(|msg: Self::Message| msg);
        let cb_clear = callback.clone();

        let table = html! {
            <div class="hero">
            <div class="container buttons">
                <button class="button is-fullwidth is-bold has-text-weight-bold"
                    onclick={move |_| cb_clear.emit(Self::Message::Clear)}>
                    {"Clear All"}
                </button>
            </div>
            <table class="table">
                <thead>
                <tr>
                    <th>{"Player"}</th>
                    <th>{"Timing"}</th>
                    <th>{"Delete"}</th>
                </tr>
                </thead>
                <tbody>
                    { self.timestamps.iter().map(move |ts| {

                        let ts_del = ts.clone();
                        let cb_del = callback.clone();
                        let onclick = Callback::from(move |_| {
                            cb_del.emit(Msg::Delete(ts_del.clone()));
                        });
                        
                        html! {
                            <tr>
                                <td>{ts.player.name()}</td>
                                <td>{ts.timestamp.clone()}</td>
                                <td>                
                                    <button class="button"
                                        {onclick}>
                                        {"Delete"}
                                    </button>
                                </td>
                            </tr>
                        }
                    } ).collect::<Html>()
                    }

                </tbody>
            </table>
            </div>
        };
        add_background(table)
    }


}

async fn get_timings() -> Vec<Timestamp> {

    reqwest::get(ApiLinks::GetTimestamp.abs_url())
        .await
        .unwrap()
        .json::<Vec<Timestamp>>()
        .await
        .unwrap()

}
async fn clear_timings() {

    reqwest::Client::new()
        .post(ApiLinks::ClearTimestamps.abs_url())
        .send()
        .await
        .unwrap();

}
async fn del_timing(timestamp: Timestamp) {

    let res = reqwest::Client::new()
        .post(ApiLinks::DelTimestamp.abs_url())
        .json(&timestamp)
        .send()
        .await;

    let log = JsValue::from_str(format!("Del Timestamp: {:?}", res).as_str());
    console::log_1(&log);

}





