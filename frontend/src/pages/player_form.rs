use crate::prelude::*;
use nq_logic::logic::api_links::get_players;
use yew::platform::spawn_local;
use yew::prelude::*;
use crate::link::Link;
use crate::pages::background::*;
use nq_logic::db::Player;

pub struct PlayerForm {
    players: Vec<Player>
}

//TODO update DB WS?

pub enum Msg {
    Refresh(Vec<Player>),
    GetPlayers,
}

impl Component for PlayerForm {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        ctx.link().send_message(Msg::GetPlayers);
        Self {
            players: Vec::new(),
        }
    }

    fn view(&self, _: &Context<Self>) -> Html {
        let form = html! {
            <div class="buttons are-medium is-centered">
    
            { self.players.iter().map(|player| {
                    html! {
                        <a class="button"
                            href={build_link(&player)}>{&player.name}
                        </a>
                    }
                } ).collect::<Html>()
            }
            </div>
    
        };
        add_background(form)
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::Refresh(new_vec) => {
                self.players = new_vec;
                true
            }
            Msg::GetPlayers => {
                let callback = ctx.link().callback(|msg| -> Self::Message { 
                    msg
                });
                spawn_local(async move {
                    match get_players().await {
                        Ok(players) => callback.emit(Msg::Refresh(players)),
                        Err(err) => {
                            log(&format!("Get Players: {err:?}"));
                            callback.emit(Msg::GetPlayers);
                        }
                    };
                });
                false
            }
        }
    }

}

fn build_link(player: &Player) -> String {
    Link::Buzzer {
        name: player.name.clone(),
    }
    .route()
}
