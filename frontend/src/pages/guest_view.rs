use crate::{
    element::background::add_background, pages::{buzzer_queue::BuzzerQueueComp, note_view::NotesComp, incognito_view::IncognitoComp, statistics::Statistics}, prelude::*, ws_handler::WsHandler 
};
use nq_logic::logic::api_links::*;

use std::str::FromStr;

use yew::{prelude::*, platform::spawn_local};

use super::set_title;

#[derive(Clone, PartialEq, Eq)]
pub enum View {
    Statistics,
    BuzzerQueue,
    Notes,
    Incognito,
    Logo,
    Login,
    Off,
}

impl FromStr for View {
    type Err = String;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        match s {
            "Statistics" => Ok(Self::Statistics),
            "BuzzerQueue" => Ok(Self::BuzzerQueue),
            "Logo" => Ok(Self::Logo),
            "Off" => Ok(Self::Off),
            "Login" => Ok(Self::Login),
            "Notes" => Ok(Self::Notes),
            "Incognito" => Ok(Self::Incognito),
            _ => Err(format!("{} is not a View", s)),
        }
    }
}

impl ToString for View {
    fn to_string(&self) -> String {
        match self {
            Self::Statistics => "Statistics".to_string(),
            Self::BuzzerQueue => "BuzzerQueue".to_string(),
            Self::Logo => "Logo".to_string(),
            Self::Off => "Off".to_string(),
            Self::Login => "Login".to_string(),
            Self::Notes => "Notes".to_string(),
            Self::Incognito => "Incognito".to_string(),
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
        set_title("Nerdquiz Guest View");

        ctx.link().send_message(Msg::GetView);
        Self {
            ws_quest: WsHandler::new(ApiLink::WSView, ctx.link().callback(Msg::ShowView)),
            view: View::Logo,
        }
    }

    fn view(&self, _: &Context<Self>) -> Html {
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
            View::Notes => {
                html! {
                    <NotesComp />
                }
            }
            View::Incognito => {
                html! {
                    <incognitoComp />
                }
            }
            View::Logo => {
                set_title("Nerdquiz Logo");
                let nothing = html! {
                    <div>
                    </div>
                };
                add_background(nothing, true)
            }
            View::Login => {
                set_title("Nerdquiz QR-Codes");
                let logins = html! {
                    <>
                    <div></div>
                    <div style="display: flex; flex-direction: row; flex-wrap: wrap; justify-content: space-around; width: 100%">
                        <div>
                            <h1 class="title is-1">{"Wifi"}</h1>
                            <figure class="image" style="width: 512px">
                                <img src="/images/QR_WifiH1.png" alt="WifiQR"/>
                            </figure>
                        </div>
                        <div>
                            <h1 class="title is-1">{"Nerdquiz App"}</h1>
                            <figure class="image" style="width: 512px">
                                <img src="/images/QR_AppH1.png" alt="NQAppQR"/>
                            </figure>
                        </div>
                    </div>
                    </>
                };
                add_background(logins, true)
            }
            View::Off => {
                set_title("Nerdquiz Off");
                html! {
                    <div style={"height: 100vh; background-color: black;"}>
                    </div>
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

