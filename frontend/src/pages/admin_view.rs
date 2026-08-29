use crate::{
    prelude::*,
    ws_handler::WsHandler,
    element::{background::*, leaderboard::create_leaderboard},
    pages::guest_view::View,
};
use nq_logic::{
    logic::{api_links::*, timestamp::Timestamp, inkognito::{InkognitoData, VisibilityUpdate}},
    db_items::*
};
use web_sys::HtmlInputElement;
use std::{collections::HashMap, str::FromStr};

use yew::{
    prelude::*,
    platform::spawn_local
};

use super::{play_audio, set_title};

// TODO Key shortcuts 4 buzzer clear and points focus
// TODO significant higlight if queue is not empty
// TODO Disable notes with only one click

pub struct AdminComp {
    game: Option<SavedGame>,
    scores: Vec<SavedScore>,
    timestamps: Vec<Timestamp>,
    notes: Vec<(SavedPlayer, String)>,
    notes_enable: Option<bool>,
    inkognito_entries: Vec<(Option<SavedPlayer>, InkognitoData)>,
    #[allow(dead_code)]
    ws_score: WsHandler,
    #[allow(dead_code)]
    ws_timestamp: WsHandler,
    #[allow(dead_code)]
    ws_note: WsHandler,
    #[allow(dead_code)]
    ws_inkognito: WsHandler,
    score_input: HashMap<PlayerName, HtmlInputElement>,
    note_input: Option<HtmlInputElement>,
    admin_inkognito_input: Option<HtmlInputElement>,
    view: Option<View>,
}

type PlayerName = String;

pub enum Msg {
    UpdateScore((Option<SavedGame>, Vec<SavedScore>)),
    ScoreInput((PlayerName, HtmlInputElement)),
    NoteInput(HtmlInputElement),
    DelScore(SavedScore),
    GetScores,
    Save,

    GetTimestamps,
    DelTimestamps,
    Delete(Timestamp),
    SetTimestamps(Vec<Timestamp>),

    SetView(View),
    GetView,

    GetNotes,
    SetNotes(Vec<(SavedPlayer, String)>),
    EnableNotes(bool),

    GetInkognito,
    SetInkognitoEntries(Vec<(Option<SavedPlayer>, InkognitoData)>),
    ToggleVisible(Option<SavedPlayer>, bool),
    AdminInkognitoInput(HtmlInputElement),
    SaveAdminInkognito,
    ShuffleInkognito,
    ClearAllTexts,

    WrongAudio,
    RightAudio
}

impl Component for AdminComp {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        set_title("Nerdquiz Admin");

        ctx.link().send_message(Msg::GetScores);
        ctx.link().send_message(Msg::GetTimestamps);
        ctx.link().send_message(Msg::GetView);
        ctx.link().send_message(Msg::GetNotes);
        ctx.link().send_message(Msg::GetInkognito);
        Self {
            game: None,
            scores: Vec::new(),
            timestamps: Vec::new(),
            notes: Vec::new(),
            notes_enable: None,
            inkognito_entries: Vec::new(),
            ws_score: WsHandler::new(ApiLink::WSScore, 
                ctx.link().callback(|_| Msg::GetScores)),
            ws_timestamp: WsHandler::new(ApiLink::WSTimestamp, 
                ctx.link().callback(|_| Msg::GetTimestamps)),
            ws_note: WsHandler::new(ApiLink::WSNote, 
                ctx.link().callback(|_| Msg::GetNotes)),
            ws_inkognito: WsHandler::new(ApiLink::WSInkognito, 
                ctx.link().callback(|_| Msg::GetInkognito)),
            score_input: HashMap::new(),
            note_input: None,
            admin_inkognito_input: None,
            view: None,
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

                let cb_clear_timestamps = ctx.link().callback(|_| Msg::DelTimestamps);
                let callback = ctx.link().callback(|msg| msg);

                let onclick_stats = ctx.link().callback(|_| Msg::SetView(View::Statistics));
                let onclick_queue = ctx.link().callback(|_| Msg::SetView(View::BuzzerQueue));
                let onclick_note = ctx.link().callback(|_| Msg::SetView(View::Notes));
                let onclick_inkognito_view = ctx.link().callback(|_| Msg::SetView(View::Inkognito));
                let onclick_logo = ctx.link().callback(|_| Msg::SetView(View::Logo));
                let onclick_off = ctx.link().callback(|_| Msg::SetView(View::Off));
                let onclick_login = ctx.link().callback(|_| Msg::SetView(View::Login));

                let check_stat = self.view.as_ref().map(|view| view == &View::Statistics).unwrap_or(false);
                let check_queue = self.view.as_ref().map(|view| view == &View::BuzzerQueue).unwrap_or(false);
                let check_logo = self.view.as_ref().map(|view| view == &View::Logo).unwrap_or(true);
                let check_off = self.view.as_ref().map(|view| view == &View::Off).unwrap_or(false);
                let check_login = self.view.as_ref().map(|view| view == &View::Login).unwrap_or(false);
                let check_view = self.view.as_ref().map(|view| view == &View::Notes).unwrap_or(false);
                let check_inkognito_view = self.view.as_ref().map(|view| view == &View::Inkognito).unwrap_or(false);

                let check_note_on = self.notes_enable.unwrap_or(true);
                let check_note_off = !check_note_on;

                let wrong_audio = ctx.link().callback(|_| Msg::WrongAudio);
                let right_audio = ctx.link().callback(|_| Msg::RightAudio);

                let onclick_enable = ctx.link().callback(|_| Msg::EnableNotes(true));
                let onclick_disable = ctx.link().callback(|_| Msg::EnableNotes(false));

                let shuffle_inkognito = ctx.link().callback(|_| Msg::ShuffleInkognito);
                let clear_all_texts = ctx.link().callback(|_| Msg::ClearAllTexts);

                let on_admin_inkognito_input = {
                    let cb = ctx.link().callback(|msg| msg);
                    Callback::from(move |event: InputEvent| {
                        if let Some(input) = event.target_dyn_into::<HtmlInputElement>() {
                            cb.emit(Msg::AdminInkognitoInput(input));
                        } else {
                            error!("Failed Admin Inkognito Input");
                        }
                    })
                };
                let onkeyup_admin_inkognito = {
                    let cb = ctx.link().callback(|_| Msg::SaveAdminInkognito);
                    Callback::from(move |event: KeyboardEvent| {
                        if event.key() == "Enter" {
                            cb.emit(());
                        }
                    })
                };
                let onsave_admin_inkognito = ctx.link().callback(|_| Msg::SaveAdminInkognito);
                let inkognito_visible_cb = ctx.link().callback(|msg| msg);

                // let container_style = "display: flex; flex-direction: column; align-items: center;";
                let overview = html!{
                    <div class="container">
                        <h1 class="title is-1">{&game.name}</h1>
                        
                        <div style={"width: 100%; display: flex; justify-content: space-between; flex-wrap: wrap; flex-direction: row"}>
                            
                            { create_leaderboard(game, &self.scores) } 

                            <div>
                                <h2 class="title is-4">{"Guest View"}</h2>
                                
                                <div class="control" style="background-color: white; padding: 5px">
                                    <label class="radio">
                                    <input type="radio" name="view" onclick={onclick_off} checked={check_off}/>
                                    {"Off"}
                                    </label>
                                    <br/> 
                                    <label class="radio">
                                    <input type="radio" name="view" onclick={onclick_logo} checked={check_logo}/>
                                    {"Logo"}
                                    </label>
                                    <br/> 
                                    <label class="radio">
                                    <input type="radio" name="view" onclick={onclick_login} checked={check_login}/>
                                    {"Login"}
                                    </label>
                                    <br/> 
                                    <label class="radio">
                                    <input type="radio" name="view" onclick={onclick_stats} checked={check_stat}/>
                                    {"Statistics"}
                                    </label>
                                    <br/> 
                                    <label class="radio">
                                    <input type="radio" name="view" onclick={onclick_queue} checked={check_queue}/>
                                    {"Buzzer Queue"}
                                    </label>
                                    <br/> 
                                    <label class="radio">
                                    <input type="radio" name="view" onclick={onclick_note} checked={check_view}/>
                                    {"Notes (reveals notes to everyone)"}
                                    </label>
                                    <br/> 
                                    <label class="radio">
                                    <input type="radio" name="view" onclick={onclick_inkognito_view} checked={check_inkognito_view}/>
                                    {"Inkognito (reveals inkognito texts to everyone)"}
                                    </label>
                                </div>
                            </div>
                            
                            <div>
                                <h2 class="title is-4">{"Notes / Inkognito Enable"}</h2>
                                <div class="control" style="background-color: white; padding: 5px">
                                    <label class="radio">
                                    <input type="radio" name="note" onclick={onclick_enable} checked={check_note_on}/>
                                    {"Enabled"}
                                    </label>
                                    <br/> 
                                    <label class="radio">
                                    <input type="radio" name="note" onclick={onclick_disable} checked={check_note_off}/>
                                    {"Disabled"}
                                    </label>
                                </div>
                            </div>
                            
                            <div>
                                <h2 class="title is-4">{"Answer Sounds"}</h2>
                                <div class="buttons are-medium is-centered">
                                    <button class="button is-bold has-text-weight-bold is-success"
                                        onclick={right_audio}>
                                        {"Right Answer"}
                                    </button>
                                    <button class="button is-bold has-text-weight-bold is-danger"
                                        onclick={wrong_audio}>
                                        {"Wrong Answer"}
                                    </button>
                                </div>
                            </div>

                            <div>
                                <h2 class="title is-4">{"Buzzer Timings"}</h2>
                                <div class="buttons are-medium is-centered">
                                    <button class="button is-bold has-text-weight-bold"
                                        onclick={cb_clear_timestamps}>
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
                                                    <td style="text-align: center">                
                                                        <button class="delete is-medium" style="vertical-align: text-top"
                                                            {onclick}>
                                                        </button>
                                                    </td>
                                                </tr>
                                            }
                                        } ).collect::<Html>()
                                        }
                    
                                    </tbody>
                                </table>
                                </div>
                        </div>

                        <div class="content">
                            <h2 class="title is-4">{"Inkognito Texts"}</h2>
                            <div class="buttons are-medium is-centered">
                                <button class="button is-bold has-text-weight-bold"
                                    onclick={shuffle_inkognito}>
                                    {"Shuffle Numbers"}
                                </button>
                                <button class="button is-bold has-text-weight-bold"
                                    onclick={clear_all_texts}>
                                    {"Clear All Texts"}
                                </button>
                            </div>
                            <table class="table">
                                <thead>
                                    <tr>
                                        <th>{"Visible"}</th>
                                        <th>{"#"}</th>
                                        <th>{"Author"}</th>
                                        <th>{"Text"}</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {
                                        self.inkognito_entries.iter().map(|(author, data)| {
                                            let author_name = author.clone().map(|p| p.name).unwrap_or_else(|| "Admin (decoy)".to_string());
                                            let onclick_toggle = {
                                                let author = author.clone();
                                                let visible = data.visible;
                                                let cb = inkognito_visible_cb.clone();
                                                Callback::from(move |_| {
                                                    cb.emit(Msg::ToggleVisible(author.clone(), !visible));
                                                })
                                            };

                                            html! {
                                                <tr>
                                                    <td style="text-align: center">
                                                        <input type="checkbox" checked={data.visible} onclick={onclick_toggle}/>
                                                    </td>
                                                    <td>{format!("#{}", data.number)}</td>
                                                    <td>{author_name}</td>
                                                    <td>
                                                        <pre style="background-color: black; color: white; margin: 0">{&data.text}</pre>
                                                    </td>
                                                </tr>
                                            }
                                        }).collect::<Html>()
                                    }
                                </tbody>
                            </table>
                            <div class="columns is-centered">
                                <div class="column is-half">
                                    <input class="input" type="text" placeholder="Admin Inkognito Text"
                                        oninput={on_admin_inkognito_input} onkeyup={onkeyup_admin_inkognito}/>
                                </div>
                                <div class="column is-narrow">
                                    <button class="button" onclick={onsave_admin_inkognito}>{"Save"}</button>
                                </div>
                            </div>

                            <h3 class="title is-5">{"Guest Preview"}</h3>
                            <div style="height: 40vh; overflow-y: auto; border: 1px solid #dbdbdb; display: flex; flex-direction: row; flex-wrap: wrap">
                                {
                                    self.inkognito_entries.iter()
                                        .filter(|(_, data)| data.visible)
                                        .map(|(_, data)| html! {
                                            <div style="background-color: black; flex-grow: 1">
                                                <h2 class="title is-4" style="color: white">
                                                    {format!("#{}", data.number)}
                                                </h2>
                                                <pre style="font-size: 1.5rem; background-color: black; color: white;">
                                                    {&data.text}
                                                </pre>
                                            </div>
                                        }).collect::<Html>()
                                }
                            </div>
                        </div>

                        <div class="content">
                            <div class="columns">
                                {
                                    game.players.iter().map(|player| {  

                                        let note = self.notes.iter().find_map(|(p, note)| if p == player {Some(note.clone())} else {None}).unwrap_or("NO NOTE FOUND".to_string());

                                        html!{
                                            <div class="column" style={"display: flex; flex-direction: column"}>
                                                <label class="title is-5" style={"margin-bottom: 0"}>{&player.name}</label>
                                                <textarea class="textarea" readonly={true} style={"flex-grow: 1"} value={note}/>
                                            </div>
                                        }
                                    }).collect::<Html>()
                                }
                            </div>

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
            Msg::GetScores => {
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
                                    callback.emit(Msg::GetScores);
                                }
                            }
                        }
                        Err(err) => {
                            error!("Get Game : {err}");
                            callback.emit(Msg::GetScores);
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
            Msg::DelTimestamps => {

                spawn_local(async move {
                    match clear_timings().await {  
                        Ok(_) => (),
                        Err(err) => error!("Clear Timings Error: {err}"),
                    };
                } );
                false
            }
            Msg::Delete(timestamp) => {

                spawn_local(async move {
                    match del_timing(timestamp).await {
                        Ok(_) => (),
                        Err(err) => error!("DelTimingError: {err}"),
                    }
                });
                false
            }
            Msg::GetTimestamps => {

                let callback = ctx.link().callback(|new_data| -> Self::Message { 
                    Self::Message::SetTimestamps(new_data)
                });

                spawn_local(async move {
                    match get_timestamps().await {
                        Ok(data) => callback.emit(data),
                        Err(err) => error!("GetTimestampsError: {err}"),
                    }
                });
                false
            }
            Msg::SetTimestamps(new_vec) => {
                self.timestamps = new_vec;
                true
            }
            Msg::SetView(view) => {
                self.view = Some(view.clone());
                spawn_local(async move {
                    match set_view(view.to_string()).await {
                        Ok(_) => (),
                        Err(err) => error!("SetViewError: {err}"),
                    }
                });
                false
            }
            Msg::GetView => {
                let callback = ctx.link().callback(Msg::SetView);

                spawn_local(async move {
                    
                    match get_view().await {
                        Ok(Some(string)) => {
                            let view = View::from_str(&string);
                            match view {
                                Ok(view) => callback.emit(view),
                                Err(err) => error!("GetViewError: {err}"),
                            };
                        },
                        Ok(None) => {},
                        Err(err) => error!("GetViewError: {err}"),
                    }
                });
                false
            }
            Msg::GetNotes => {
                let callback = ctx.link().callback(Msg::SetNotes);

                spawn_local(async move {
                    match get_notes().await {
                        Ok(notes) => callback.emit(notes),
                        Err(err) => error!("GetNotesError: {err}"),
                    }
                });
                false
            }
            Msg::EnableNotes(enable) => {
                self.notes_enable = Some(enable);
                spawn_local(async move {
                    match enable_notes(enable).await {
                        Ok(_) => (),
                        Err(err) => error!("EnableNotesError: {err}"),
                    }
                });
                false
            }
            Msg::SetNotes(notes) => {
                self.notes = notes;
                true
            }
            Msg::GetInkognito => {
                let callback = ctx.link().callback(Msg::SetInkognitoEntries);

                spawn_local(async move {
                    match get_inkognito().await {
                        Ok(entries) => callback.emit(entries),
                        Err(err) => error!("GetInkognitoError: {err}"),
                    }
                });
                false
            }
            Msg::SetInkognitoEntries(entries) => {
                self.inkognito_entries = entries;
                true
            }
            Msg::ToggleVisible(author, visible) => {
                spawn_local(async move {
                    match set_inkognito_visible(VisibilityUpdate::new(author, visible)).await {
                        Ok(_) => (),
                        Err(err) => error!("ToggleVisibleError: {err}"),
                    }
                });
                false
            }
            Msg::AdminInkognitoInput(input) => {
                self.admin_inkognito_input = Some(input);
                false
            }
            Msg::SaveAdminInkognito => {
                if let Some(input) = self.admin_inkognito_input.clone() {
                    let text = input.value();
                    spawn_local(async move {
                        match set_admin_inkognito(text).await {
                            Ok(_) => (),
                            Err(err) => error!("SaveAdminInkognitoError: {err}"),
                        }
                    });
                }
                false
            }
            Msg::ShuffleInkognito => {
                spawn_local(async move {
                    match shuffle_inkognito().await {
                        Ok(_) => (),
                        Err(err) => error!("ShuffleInkognitoError: {err}"),
                    }
                });
                false
            }
            Msg::ClearAllTexts => {
                spawn_local(async move {
                    match clear_all_texts().await {
                        Ok(_) => (),
                        Err(err) => error!("ClearAllTextsError: {err}"),
                    }
                });
                false
            }
            Msg::WrongAudio => {
                spawn_local(async move {
                    play_audio("audio/answer/wrong_answer.mp3");
                });
                false
            }
            Msg::RightAudio => {
                spawn_local(async move {
                    play_audio("audio/answer/right_answer.mp3");
                });
                false
            }
        }
    }


}


impl AdminComp {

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
