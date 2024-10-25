use crate::{
    prelude::*, 
    ws_handler::WsHandler, 
    link::Link
};
use nq_logic::logic::{
    timestamp::Timestamp,
    api_links::{ApiLink, get_timestamps}
};
use web_sys::window;
use yew::{
    prelude::*, 
    platform::spawn_local
};

use super::set_title;

pub struct BuzzerQueueComp {
    timestamps: Vec<Timestamp>,
    #[allow(dead_code)]
    ws: WsHandler,
    height: u32,
}

pub enum Msg {
    Refresh(Vec<Timestamp>),
    UpdateTimestamps,
}

impl Component for BuzzerQueueComp { 
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        set_title("Nerdquiz Buzzer Queue");

        ctx.link().send_message(Msg::UpdateTimestamps);
        let ws_callback = ctx.link().callback(|_| Msg::UpdateTimestamps);

        let window = window().expect("should have a Window");
        let height = (window.inner_height().unwrap().as_f64().unwrap() * 0.90) as u32;

        Self {  
            timestamps: vec![], 
            ws: WsHandler::new(ApiLink::WSTimestamp, ws_callback),
            height
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::Refresh(new_vec) => {
                self.timestamps = new_vec;
                true
            }
            Msg::UpdateTimestamps => {

                let callback = ctx.link().callback(|new_data| -> Self::Message { 
                    Self::Message::Refresh(new_data)
                });

                spawn_local(async move {
                    match get_timestamps().await {
                        Ok(vec) => callback.emit(vec),
                        Err(err) => error!("Get Timestamps: {}", err),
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
                    style="background-color: #000; color: white">{"Hit the buzzer!"}</div>
            },
            |ts| {
                let player = &ts.player;
                let style = format!("display: flex; flex-direction: column; justify-content: space-between; background-color: {}; color: {};", player.color, player.cal_font_color());
                let img = format!("images/avatar/{}",player.avatar);
                let img_style = format!("max-height: {}px; width: auto", self.height);

                html! {
                    <div class="person active" {style}>
                        <figure class="image">
                            <img src={img} alt={player.name.clone()} style={img_style}/>
                        </figure>
                    </div>
                }
            });

        //TODO improve player layout
        let mut rest = Option::None;
        if self.timestamps.len() > 1 {
            rest = Option::Some(self.timestamps[1..].iter().map(move |ts| {
                
                let player = &ts.player;
                let style = format!("background-color: {}; color: {};", player.color, player.cal_font_color());

                html! {
                    <div class="person" {style}>{&player.name}</div>
                }
            } ).collect::<Html>());
        }


        html! {
            <div class="queue">
                <a href={Link::Home.route()} class="home">
                    <span class="icon is-large">
                        <img src="icons/home.svg"/>
                    </span>
                </a>
            { first }
            { rest.unwrap_or(html!{<div></div>}) }
            </div>
        }
    }


}


