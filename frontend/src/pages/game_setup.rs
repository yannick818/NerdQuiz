use crate::{
    prelude::*,
    ws_handler::WsHandler,
    element::background::*,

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

//TODO create player or game
type GameSettings = (Option<HtmlInputElement>, HashMap<ActivePlayer, Option<HtmlInputElement>>);

pub struct SetupComp {
    players: Vec<ActivePlayer>,
    games: Vec<ActiveGame>,
    active_game: Option<ActiveGame>,
    sounds: Vec<String>,
    avatars: Vec<String>,
    #[allow(dead_code)]
    ws: WsHandler,
    game_settings: HashMap<ActiveGame, GameSettings>

}

pub enum Msg {
    SaveInfos(GameSetup),
    Refresh,
    SetActive(ActiveGame),
    GameNameInput((ActiveGame, HtmlInputElement)),
    GamePlayerInput((ActiveGame, (ActivePlayer, HtmlInputElement))),
    SaveGame(ActiveGame),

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
            game_settings: HashMap::new(),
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

                        let oninput  = {
                            
                            let cb = ctx.link().callback(Msg::GameNameInput);
                            let game = game.clone();
                            Callback::from(move |event: InputEvent| {

                                if let Some(input) = event.target_dyn_into::<HtmlInputElement>() {
                                    // log(&format!("Input: {:#?}", input.value()));
                                    cb.emit((game.clone(), input));
                                } else {
                                    error!("failed game name input");
                                }
                            })
                        };

                        let on_save = {
                            let cb = ctx.link().callback(Msg::SaveGame);
                            let game = game.clone();
                            Callback::from(move |_| {
                                cb.emit(game.clone());
                            })
                        };

                        html! {
                            <tr>
                                <td><input class="input" type="text" value={game.name.clone()} {oninput}/></td>
                                <td><input type="radio" name="active" checked={is_active} onclick={set_active}/></td>
                                <td><div style={"display: flex; flex-direction: column"}>
                                        {
                                            for self.players.iter().map(|player| {
                                                let choosen = game.players.iter().any(|p| p == player);

                                                let on_check = {
                                                    let cb = ctx.link().callback(Msg::GamePlayerInput);
                                                    let game = game.clone();
                                                    let player = player.clone();  
                                                    Callback::from(move |event: Event| {

                                                        if let Some(input) = event.target_dyn_into::<HtmlInputElement>() {
                                                            // log(&format!("Input: {:#?}", input.value()));
                                                            cb.emit((game.clone(), (player.clone(), input)));
                                                        } else {
                                                            error!("failed game player Input");
                                                        }
                                                    })
                                                };
                    
                                                html! {
                                                    <label class="checkbox">
                                                        <input type="checkbox" checked={choosen} onchange={on_check.clone()}/>
                                                        {player.name.clone()}
                                                    </label>
                                                }
                                            })
                                        }
                                </div></td>
                                <td><button class="button" onclick={on_save}>{"Save"}</button></td>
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
                self.game_settings = self.games.iter()
                .map(|game| {
                    let players = game.players.iter().map(|player| {
                        (player.clone(), None)
                    }).collect();
                    (game.clone(), (None, players))
                })
                .collect();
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
            Msg::GameNameInput((game, new_input)) => {

                match self.game_settings.get_mut(&game) {
                    Some((input, _)) => {
                        *input = Some(new_input);
                    },
                    None => {
                        error!("No input for game: {:#?}", game)
                    }
                
                }

                false
            }
            Msg::GamePlayerInput((game, (player, new_input))) => {

                match self.game_settings.get_mut(&game) {
                    Some((_, players)) => {
                        players.insert(player, Some(new_input));
                    },
                    None => {
                        error!("No input for game: {:#?}", game);
                    }
                }
                false
            }
            Msg::SaveGame(mut game) => {
                // info!("Save Game: {:#?}", game);

                match self.game_settings.get_mut(&game) {
                    Some((name_input, players_input)) => {
                        if let Some(name_input) = name_input {
                            game.name = name_input.value();
                        }

                        // info!("Players Game: {:#?}", players_input);

                        game.players = players_input.iter()
                        .filter_map(|(player, input)| {
                            let selected = input.as_ref().map(|input| input.checked());
                            match selected {
                                Some(true) => Some(player.clone()),
                                Some(false) => None,
                                None => Some(player.clone()),
                            }

                        })
                        .collect();

                        // info!("Save Game: {:#?}", game);

                        spawn_local(async move {
                            match change_game(&game).await {
                                Ok(_) => {},
                                Err(e) => error!("Error while changing game: {e}"),
                            }
                        });


                    },
                    None => {
                        info!("No input for game: {:#?}", game);
                    }
                }

                false
            }
        }
    }
}