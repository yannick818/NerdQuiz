use crate::prelude::*;
use nq_logic::logic::{
    timestamp::Timestamp,
    api_links::*,
};
use crate::pages::background::*;
use yew::{
    prelude::*, 
    platform::spawn_local
};
use web_sys::WebSocket;
use wasm_bindgen::{
    closure::Closure,
    JsValue,
    JsCast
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
            ws: WebSocket::new(&ApiLink::WebSocket.abs_url()).expect("Websocket not opened") 
        };

        let update_cb = ctx.link().callback(|msg: Msg| msg);

        let on_message = Closure::wrap(Box::new(move |event: web_sys::MessageEvent| {
            let data: JsValue = event.data();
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
            Msg::Clear => {
                let callback = ctx.link().callback(|_| -> Self::Message { 
                    Self::Message::UpdateTable
                });

                spawn_local(async move {
                    match clear_timings().await {  
                        Ok(_) => callback.emit(()),
                        Err(err) => log(&format!("Clear Timings Error: {err:?}")),
                    };
                } );
                false
            }
            Msg::UpdateTable => {

                let callback = ctx.link().callback(|new_data| -> Self::Message { 
                    Self::Message::Refresh(new_data)
                });

                spawn_local(async move {
                    match get_timestamps().await {
                        Ok(data) => callback.emit(data),
                        Err(err) => log(&format!("GetTimestampsError: {err:?}")),
                    }
                });
                false
            }
            Msg::Delete(timestamp) => {
                let callback = ctx.link().callback(|_| -> Self::Message { 
                    Self::Message::UpdateTable
                });

                spawn_local(async move {
                    match del_timing(timestamp).await {
                        Ok(_) => callback.emit(()),
                        Err(err) => log(&format!("DelTimingError: {err:?}")),
                    }
                });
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

