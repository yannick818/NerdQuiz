use crate::{
    prelude::*,
    ws_handler::WsHandler,
    element::{background::*, leaderboard::create_leaderboard},
    pages::guest_view::View,
};
use js_sys::Atomics::add;
use nq_logic::{
    logic::{api_links::*, timestamp::Timestamp},
    db_items::*
};
use web_sys::HtmlInputElement;
use std::{collections::HashMap, str::FromStr};

use yew::{
    prelude::*,
    platform::spawn_local
};

//TODO create player or game

pub struct SetupComp {
    players: Vec<ActivePlayer>,
    games: Vec<ActiveGame>,
    active_game: Option<ActiveGame>,
    sounds: Vec<String>,
    avatars: Vec<String>,
    #[allow(dead_code)]
    ws: WsHandler,

}

pub enum Msg {
    SaveInfos(GameSetup),
    Refresh,
    SetActive(ActiveGame),
}

impl Component for SetupComp {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        ctx.link().send_message(Msg::Refresh);
        Self {
            players: Vec::new(),
            games: Vec::new(),
            active_game: None,
            sounds: Vec::new(),
            avatars: Vec::new(),
            ws: WsHandler::new(ApiLink::WSScore, ctx.link().callback(|_| Msg::Refresh)),
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {


        let html = html! {
            <div class="container">
                <h1 class="title is-1">{"Game Setup"}</h1>
                <h4 class="title is-4">{"Player"}</h4>
                <table class="table">
                    <thead>
                    <tr>
                        <th>{"Name"}</th>
                        <th>{"Order"}</th>
                        <th>{"Color"}</th>
                        <th>{"Sound"}</th>
                        <th>{"Avatar"}</th>
                        // <th>{"Save"}</th>
                    </tr>
                    </thead>
                    <tbody>
                    {for self.players.iter().map(|player| {
                        html! {
                            <tr>
                                <td><input class="input" type="text" value={player.name.clone()}/></td>
                                <td><input class="input" type="number" value={player.order.to_string()}/></td>
                                <td><input class="input" type="color" value={player.color.clone()}/></td>
                                <td><div class="select">
                                    <select>
                                        {
                                            for self.sounds.iter().map(|sound| {
                                                let selected = sound == &player.sound;
                                                html! {
                                                    <option {selected}>{sound}</option>
                                                }
                                            })
                                        }
                                    </select>
                                </div></td>
                                <td><div class="select">
                                    <select>
                                        {
                                            for self.avatars.iter().map(|avatar| {
                                                let selected = avatar == &player.avatar;
                                                html! {
                                                    <option {selected}>{avatar}</option>
                                                }
                                            })
                                        }
                                    </select>
                                </div></td>
                            </tr>
                        }
                    })}
                    </tbody>
                </table>

                <h4 class="title is-4">{"Games"}</h4>
                <table class="table">
                    <thead>
                    <tr>
                        <th>{"Name"}</th>
                        <th>{"Active"}</th>
                        <th>{"Player"}</th>
                        <th>{"Save"}</th>
                    </tr>
                    </thead>
                    <tbody>
                    {for self.games.iter().map(|game| {
                        let is_active = self.active_game.as_ref()
                        .map(|active_game| active_game == game)
                        .unwrap_or(false);
                        
                        let send_game = game.clone();
                        let set_active = ctx.link().callback(move |_| {
                            Msg::SetActive(send_game.clone())
                        });
                    
                        html! {
                            <tr>
                                <td><input class="input" type="text" value={game.name.clone()}/></td>
                                <td><input type="radio" name="active" checked={is_active} onclick={set_active}/></td>
                                <td><div style={"display: flex; flex-direction: column"}>
                                        {
                                            for self.players.iter().map(|player| {
                                                let choosen = game.players.iter().any(|p| p == player);
                                                html! {
                                                    <label class="checkbox">
                                                        <input type="checkbox" checked={choosen}/>
                                                        {player.name.clone()}
                                                    </label>
                                                }
                                            })
                                        }
                                </div></td>
                            </tr>
                        }
                    })}
                    </tbody>
                </table>


            </div>

        };
        add_background(html, false)
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::SaveInfos(setup) => {
                self.players = setup.players;
                self.games = setup.games;
                self.active_game = setup.active_game;
                self.sounds = setup.sounds;
                self.avatars = setup.avatars;
                true
            }
            Msg::Refresh => {

                let cb = ctx.link().callback(Msg::SaveInfos);
                spawn_local(async move {
                    match get_setup().await {
                        Ok(setup) => cb.emit(setup),
                        Err(e) => error!("Error while getting setup: {e}"),
                    }
                });
                false
            }
            Msg::SetActive(game) => {
                spawn_local(async move {
                    match set_game(&game).await {
                        Ok(_) => {},
                        Err(e) => error!("Error while setting active game: {e}"),
                    }
                });
                false
            }
        }
    }
}