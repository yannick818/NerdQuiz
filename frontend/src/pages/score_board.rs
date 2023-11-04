use std::collections::HashMap;

use crate::prelude::*;
use crate::ws_handler::WsHandler;
use nq_logic::logic::api_links::{get_game, ApiLink};
use yew::platform::spawn_local;
use yew::prelude::*;
use crate::link::Link;
use crate::pages::background::*;
use nq_logic::db_items::*;

pub struct ScoreComp {
    game: Option<Game>,
    scores: Vec<Score>,
    #[allow(dead_code)]
    ws: WsHandler,
}

//TODO update DB WS?

pub enum Msg {
    LoadGame(Option<Game>),
    UpdateScore(Vec<Score>),
    GetScore,
    GetGame,
}

struct Summery {
    sum: i32,
    name: String,
}

impl From<Player> for Summery {
    fn from(player: Player) -> Self {
        Summery { sum: 0, name: player.name }
    }
}

impl Component for ScoreComp {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        ctx.link().send_message(Msg::GetGame);
        Self {
            game: None,
            scores: Vec::new(),
            ws: WsHandler::new(ApiLink::WSScore, ctx.link().callback(|_| Msg::GetScore)),
        }
    }

    fn view(&self, _: &Context<Self>) -> Html {
        let form = match &self.game {
            Some(game) => {

                let mut summery: HashMap<String, i32> = game.players.iter()
                .map(|p| (p.name.clone(), 0))
                .collect::<HashMap<String, i32>>();

                for score in &self.scores {
                    match summery.get_mut(&score.player.name) {
                        Some(sum) => {
                            *sum += score.points;
                        }
                        None => log(&format!("Player {} not found", &score.player.name)),
                    }
                }

                let mut vec: Vec<(&String, &i32)> = summery.iter().collect();
                vec.sort_by(|a, b| a.1.cmp(b.1));

                let overview = html!{
                    <table class="table">
                        <thead>
                            <tr>
                                <th>{"Place"}</th>
                                <th>{"Player"}</th>
                                <th>{"Score"}</th>
                            </tr>
                        </thead>
                        <tbody>
                            {
                                vec.iter().enumerate().map(|(i, (name, sum))| {
                                    html!{
                                        <tr>
                                            <td>{i+1}</td>
                                            <td>{name}</td>
                                            <td>{sum}</td>
                                        </tr>
                                    }
                                }).collect::<Html>()
                            }
                        </tbody>
                    </table>
                };

                overview

            }
            None => {
                html! {
                    <h3>{"no active game..."}</h3>
                }
            }
        };


        add_background(form, false)
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        true
    }

}
