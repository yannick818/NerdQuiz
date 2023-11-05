use crate::{
    prelude::*,
    pages::background::add_background,
    ws_handler::WsHandler
};
use nq_logic::logic::{
    timestamp::Timestamp,
    api_links::*,
};
use yew::{
    prelude::*, 
    platform::spawn_local
};

//TODO remove update callbacks bcs of ws?

pub struct TimingComp {
    timestamps: Vec<Timestamp>,
    #[allow(dead_code)]
    ws: WsHandler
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
        let update_cb = ctx.link().callback(|_| Msg::UpdateTable);

        Self {  
            timestamps: Vec::new(), 
            ws: WsHandler::new(ApiLink::WSTimestamp, update_cb) 
        }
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
            <div>
            <div class="buttons are-medium is-centered">
                <button class="button is-bold has-text-weight-bold"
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

                        let onclick = {
                            let ts = ts.clone();
                            let cb = callback.clone();
                            Callback::from(move |_| {
                                cb.emit(Msg::Delete(ts.clone()));
                            })
                        };
                        
                        html! {
                            <tr>
                                <td>{&ts.player.name}</td>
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
        add_background(table, true)
    }


}

