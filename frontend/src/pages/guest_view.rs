use crate::{
    prelude::*,
    ws_handler::WsHandler,
    pages::{statistics::Statistics, buzzer_queue::BuzzerQueueComp}
};
use nq_logic::logic::api_links::*;

use std::str::FromStr;

use yew::{prelude::*, platform::spawn_local};

#[derive(Clone, PartialEq, Eq)]
pub enum View {
    Statistics,
    BuzzerQueue,
}

impl FromStr for View {
    type Err = String;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        match s {
            "Statistics" => Ok(Self::Statistics),
            "BuzzerQueue" => Ok(Self::BuzzerQueue),
            _ => Err(format!("{} is not a View", s)),
        }
    }
}

impl ToString for View {
    fn to_string(&self) -> String {
        match self {
            Self::Statistics => "Statistics".to_string(),
            Self::BuzzerQueue => "BuzzerQueue".to_string(),
        }
    }
}

pub struct GuestComp {
    #[allow(dead_code)]
    ws_quest: WsHandler,
    view: View,
}

pub enum Msg {
    ShowView(Option<String>),
    GetView,
}

impl Component for GuestComp {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        ctx.link().send_message(Msg::GetView);
        Self {
            ws_quest: WsHandler::new(ApiLink::WSView, ctx.link().callback(Msg::ShowView)),
            view: View::BuzzerQueue,
        }
    }

    fn view(&self, _: &Context<Self>) -> Html {
        //TODO add no view option?
        match self.view {
            View::Statistics => {
                html! {
                    <Statistics />
                }
            }
            View::BuzzerQueue => {
                html! {
                    <BuzzerQueueComp />
                }
            }
        }

    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::ShowView(Some(message)) => {
                // info!("WS View: {message}");

                match View::from_str(&message) {
                    Ok(view) => {
                        self.view = view;
                        true
                    }
                    Err(e) => {
                        error!("Error parsing View: {}", e);
                        false
                    }
                }
            }
            Msg::ShowView(None) => {
                info!("No data from WS");
                false
            }
            Msg::GetView => {

                let callback = ctx.link().callback(Msg::ShowView);
                spawn_local(async move {
                    let view = get_view().await;
                    match view {
                        Ok(view) => {
                            callback.emit(view);
                        }
                        Err(e) => {
                            error!("Error getting View: {}", e);
                        }
                    }
                });

                false
            }
        }
    }
}

