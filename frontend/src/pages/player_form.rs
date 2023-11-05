use crate::{
    prelude::*,
    ws_handler::WsHandler,
    link::Link,
    pages::background::*
};
use nq_logic::{
    logic::api_links::*,
    db_items::*
};
use yew::{
    prelude::*,
    platform::spawn_local
};

pub struct PlayerForm {
    game: Option<ActiveGame>,
    #[allow(dead_code)]
    ws: WsHandler
}

pub enum Msg {
    Refresh(Option<ActiveGame>),
    GetGame,
}

impl Component for PlayerForm {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        ctx.link().send_message(Msg::GetGame);
        Self {
            game: None,
            ws: WsHandler::new(ApiLink::WSScore, ctx.link().callback(|_| Msg::GetGame)),
        }
    }

    fn view(&self, _: &Context<Self>) -> Html {

        let form = match &self.game {
            None => {
                html! {
                    <h3>{"Loading players..."}</h3>
                }
            }
            Some(game) => {
                let mut players = game.players.clone();
                players.sort();
                html! {
                    <div class="buttons are-medium is-centered">
            
                    { players.iter().map(|player| {
                            html! {
                                <a class="button"
                                    href={build_link(player)}>{&player.name}
                                </a>
                            }
                        } ).collect::<Html>()
                    }
                    </div>
                }
            }
        };

        add_background(form, true)
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::Refresh(game) => {
                self.game = game;
                true
            }
            Msg::GetGame => {
                let callback = ctx.link().callback(|msg| -> Self::Message { 
                    msg
                });
                spawn_local(async move {
                    match get_game().await {
                        Ok(game) => callback.emit(Msg::Refresh(game)),
                        Err(err) => {
                            log(&format!("Get Game : {err:?}"));
                            callback.emit(Msg::GetGame);
                        }
                    };
                });
                false
            }
        }
    }

}

fn build_link(player: &ActivePlayer) -> String {
    Link::Buzzer {
        name: player.name.clone(),
    }
    .route()
}
