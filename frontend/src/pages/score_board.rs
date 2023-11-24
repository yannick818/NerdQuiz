use crate::{
    prelude::*,
    ws_handler::WsHandler,
    element::{background::*, leaderboard::create_leaderboard}
};
use nq_logic::{
    logic::api_links::*,
    db_items::*
};
use web_sys::HtmlInputElement;
use std::collections::HashMap;

use yew::{
    prelude::*,
    platform::spawn_local
};

//TODO edit scores?
//TODO also show timings and tab switcher (all in one)

pub struct ScoreComp {
    game: Option<ActiveGame>,
    scores: Vec<ActiveScore>,
    #[allow(dead_code)]
    ws: WsHandler,
    score_input: HashMap<PlayerName, HtmlInputElement>,
    note_input: Option<HtmlInputElement>,
}

type PlayerName = String;

pub enum Msg {
    UpdateScore((Option<ActiveGame>, Vec<ActiveScore>)),
    ScoreInput((PlayerName, HtmlInputElement)),
    NoteInput(HtmlInputElement),
    DelScore(ActiveScore),
    Refresh,
    Save,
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
            score_input: HashMap::new(),
            note_input: None,
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let form = match &self.game {
            Some(game) => {

                let onsave = ctx.link().callback(|_| Msg::Save);
                let onkeyup = {
                    let cb =  ctx.link().callback(|_| Msg::Save);
                    Callback::from(move |event :KeyboardEvent| {
                        if event.key() == "Enter" {
                            cb.emit(());
                        }
                    })
                };
                let onnote = {
                    let cb = ctx.link().callback(|msg| msg);
                    Callback::from(move |event :InputEvent| {
                        if let Some(input) = event.target_dyn_into::<HtmlInputElement>() {
                            cb.emit(Msg::NoteInput(input));
                        } else {
                            error!("Failed Note Input");
                        }
                    })
                };

                // let container_style = "display: flex; flex-direction: column; align-items: center;";
                let overview = html!{
                    <div class="container">
                        { create_leaderboard(game, &self.scores) } 
                        <div class="content">
                            <div class="columns">
                                {
                                    game.players.iter().map(|player| {  

                                        let name = player.name.clone();
                                        let cb = ctx.link().callback( |msg| msg);
                                        let oninput = Callback::from(move |event :InputEvent| {
                                            if let Some(input) = event.target_dyn_into::<HtmlInputElement>() {
                                                // log(&format!("Input: {:#?}", input.value()));
                                                cb.emit(Msg::ScoreInput((name.clone(), input)));
                                            } else {
                                                error!("Failed Player Score Input");
                                            }
                                        });

                                        html!{
                                            <div class="column">
                                                <label class="title is-5">{&player.name}</label>
                                                <input class="input" type="number" step="50" placeholder="0" 
                                                    {oninput} onkeyup={onkeyup.clone()}/>
                                            </div>
                                        }
                                    }).collect::<Html>()
                                }
                            </div>
                            <div class="columns is-centered">
                                <div class="column is-half">
                                    <input class="input" type="text" placeholder="Note" oninput={onnote} {onkeyup}/>
                                </div>
                                <div class="column is-narrow">
                                    <button class="button" onclick={onsave}>{"Save"}</button>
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
                                    <th>{"Delete"}</th>
                                </tr>
                            </thead>
                            <tbody>
                                {
                                    self.scores.iter().map(|score| {
                                        let onclick = {
                                            let score = score.clone();
                                            let cb = ctx.link().callback(Msg::DelScore);
                                            Callback::from(move |_| {
                                                cb.emit(score.clone());
                                            })
                                        };

                                        html!{
                                            <tr>
                                                <td>{&score.player.name}</td>
                                                <td>{&score.points}</td>
                                                <td>{&score.time}</td>
                                                <td>{&score.note}</td>
                                                <td style="text-align: center">
                                                    <button class="delete is-medium" {onclick} style="vertical-align: text-top"></button>
                                                </td>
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
                                    error!("Get Scores: {err}");
                                    callback.emit(Msg::Refresh);
                                }
                            }
                        }
                        Err(err) => {
                            error!("Get Game : {err}");
                            callback.emit(Msg::Refresh);
                        }
                    };
                });
                false
            }
            Msg::ScoreInput((name, score)) => {
                self.score_input.insert(name, score);
                false
            }
            Msg::NoteInput(note) => {
                self.note_input = Some(note);
                false
            }
            Msg::Save => {

                match self.create_score() {

                    Ok(scores) => {

                        // info!("Scores: {:#?}", scores);
                        if !scores.is_empty() {
                            spawn_local(async move {
                                match add_score(scores).await {
                                    Ok(_) => (),
                                    Err(err) => error!("Add Score Error: {err}"),
                                }
                            });
                        }
                        self.note_input.iter().for_each(|input| input.set_value(""));
                        self.note_input = None;
                        self.score_input.iter().for_each(|(_, input)| input.set_value(""));
                        self.score_input.clear();
                        true
                    }
                    Err(err) => {
                        error!("Create Score Error: {err}");
                        false
                    }
                }

            }
            Msg::DelScore(score ) => {
                spawn_local(async move {
                    match del_score(score).await {
                        Ok(_) => (),
                        Err(err) => error!("Del Score Error: {err}"),
                    }
                });
                false
            },
        }
    }


}


impl ScoreComp {

    fn create_score(&mut self) -> Result<Vec<NewScore>> {

        let game = self.game.clone().ok_or(UIError::General("No active game".to_string()))?;
        let note = self.note_input.clone().map(|input| input.value()).unwrap_or_default();

        self.score_input.iter()
        .filter_map(|(name, input)| {

            let score = input.value().parse::<i32>();
            if score.clone().is_ok_and(|val| val != 0) {
                Some((name, score))
            } else {
                None
            }

        })
        .map(|(name, input)| {

            let score = input?;
            let player = game.players.iter().find(|player| player.name.eq(name)).ok_or(UIError::General("Player not found".to_string()))?.clone();
            Ok(Score::new(game.clone(), player, score, note.clone()))

        }).collect()

    }

}