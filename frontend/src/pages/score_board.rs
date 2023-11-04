use crate::{
    prelude::*,
    ws_handler::WsHandler,
    pages::background::*
};
use nq_logic::{
    logic::api_links::*,
    db_items::*
};
use std::collections::HashMap;

use yew::{
    prelude::*,
    platform::spawn_local
};

pub struct ScoreComp {
    game: Option<Game>,
    scores: Vec<Score>,
    #[allow(dead_code)]
    ws: WsHandler,
}

pub enum Msg {
    UpdateScore((Option<Game>, Vec<Score>)),
    Refresh,
}

impl Component for ScoreComp {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        ctx.link().send_message(Msg::Refresh);
        Self {
            game: None,
            scores: Vec::new(),
            ws: WsHandler::new(ApiLink::WSScore, ctx.link().callback(|_| Msg::Refresh)),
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
                vec.sort_by(|a, b| a.1.cmp(b.1).reverse());

                //(place, sum)
                let mut last = (usize::MIN, i32::MAX);

                let container_style = "display: flex; flex-direction: column; align-items: center;";
                let overview = html!{
                    <div class="container" style={container_style}>
                        <h1 class="title">{&game.name}</h1>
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
                                        let place = if **sum < last.1 {
                                            i+1
                                        } else {
                                            last.0
                                        };
                                        last = (place, **sum);
                                        // log(&format!("Place:{} Sum:{}", last.0, last.1));
                                        html!{
                                            <tr>
                                                <td>{place}</td>
                                                <td>{name}</td>
                                                <td>{sum}</td>
                                            </tr>
                                        }
                                    }).collect::<Html>()
                                }
                            </tbody>
                        </table>
                        <div>
                            <div class="field is-grouped">
                                {
                                    game.players.iter().map(|player| {
                                        html!{
                                            // <div class="control">
                                                <div class="field">
                                                    <label class="label">{&player.name}</label>
                                                    <div class="control">
                                                        <input class="input" type="number" step="50" placeholder="0"/>
                                                    </div>
                                                </div>
                                            // </div>
                                        }
                                    }).collect::<Html>()
                                }
                            </div>
                            <div class="field is-grouped">
                                <div class="field">
                                    <div class="control is-expanded">
                                        <input class="input" type="text" placeholder="Note"/>
                                    </div>
                                </div>
                                <div class="field">
                                    <div class="control">
                                        <button class="button">{"Save"}</button>
                                    </div>
                                </div>
                            </div>
                        </div>
                        <table class="table">
                            <thead>
                                <tr>
                                    <th>{"Player"}</th>
                                    <th>{"Score"}</th>
                                    <th>{"Time"}</th>
                                    <th>{"Note"}</th>
                                </tr>
                            </thead>
                            <tbody>
                                {
                                    self.scores.iter().map(|score| {
                                        html!{
                                            <tr>
                                                <td>{&score.player.name}</td>
                                                <td>{&score.points}</td>
                                                <td>{&score.time}</td>
                                                <td>{&score.note}</td>
                                            </tr>
                                        }
                                    }).collect::<Html>()
                                }
                            </tbody>
                        </table>
                    </div>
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
        match msg {
            Msg::UpdateScore((game, scores)) => {
                let mut scores = scores;
                scores.sort_by(|a,b| b.cmp(a));
                self.game = game;
                self.scores = scores;
                true
            }
            Msg::Refresh => {
                let callback = ctx.link().callback(|msg| -> Self::Message {
                    msg
                });
                spawn_local(async move {
                    match get_game().await {
                        Ok(game) => {
                            match get_scores().await {
                                Ok(scores) => callback.emit(Msg::UpdateScore((game, scores))),
                                Err(err) => {
                                    log(&format!("Get Scores: {err:?}"));
                                    callback.emit(Msg::Refresh);
                                }
                            }
                        }
                        Err(err) => {
                            log(&format!("Get Game : {err:?}"));
                            callback.emit(Msg::Refresh);
                        }
                    };
                });
                false
            }
        }
    }

}
