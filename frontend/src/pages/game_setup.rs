use crate::{
    prelude::*,
    ws_handler::WsHandler,
    element::background::*,

};
use nq_logic::{
    logic::api_links::*,
    db_items::*
};
use web_sys::{HtmlInputElement, HtmlSelectElement};
use std::collections::HashSet;

use yew::{
    prelude::*,
    platform::spawn_local
};

use super::set_title;

//TODO audio and avatar preview
//TODO connect audio and avatar with player

pub struct SetupComp {
    players: Vec<SavedPlayer>,
    games: Vec<SavedGame>,
    active_game: Option<SavedGame>,
    sounds: Vec<String>,
    avatars: Vec<String>,
    #[allow(dead_code)]
    ws: WsHandler,
    changed_games: HashSet<SavedGame>,
    changed_players: HashSet<SavedPlayer>,

}

pub enum Msg {
    SaveInfos(GameSetup),
    Refresh,

    SetActive(SavedGame),

    GameNameInput((SavedGame, HtmlInputElement)),
    GamePlayerInput((SavedGame, (SavedPlayer, HtmlInputElement))),
    SaveGame(SavedGame),

    PlayerName((SavedPlayer, HtmlInputElement)),
    PlayerOrder((SavedPlayer, HtmlInputElement)),
    PlayerColor((SavedPlayer, HtmlInputElement)),
    PlayerSound((SavedPlayer, HtmlSelectElement)),
    PlayerAvatar((SavedPlayer, HtmlSelectElement)),
    SavePlayer(SavedPlayer),

    NewPlayer,
    NewGame,
}

impl Component for SetupComp {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        set_title("Nerdquiz Setup");

        ctx.link().send_message(Msg::Refresh);
        Self {
            players: Vec::new(),
            games: Vec::new(),
            active_game: None,
            sounds: Vec::new(),
            avatars: Vec::new(),
            ws: WsHandler::new(ApiLink::WSScore, ctx.link().callback(|_| Msg::Refresh)),
            changed_games: HashSet::new(),
            changed_players: HashSet::new(),
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {

        let on_new_player = ctx.link().callback(|_| Msg::NewPlayer);
        let on_new_game = ctx.link().callback(|_| Msg::NewGame);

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
                        <th>{"Save"}</th>
                    </tr>
                    </thead>
                    <tbody>
                    {for self.players.iter().map(|player| {

                        fn cb_factory<M>(ctx: &Context<SetupComp>, player: &SavedPlayer, msg: M) -> Callback<InputEvent> 
                            where M: Fn((SavedPlayer, HtmlInputElement)) -> Msg + 'static {
                            let cb = ctx.link().callback(msg);
                            let player = player.clone();
                            Callback::from(move |event: InputEvent| {

                                if let Some(input) = event.target_dyn_into::<HtmlInputElement>() {
                                    // log(&format!("Input: {:#?}", input.value()));
                                    cb.emit((player.clone(), input));
                                } else {
                                    error!("failed player name input");
                                }
                            })
                        }

                        let on_name = cb_factory(ctx, player, Msg::PlayerName);
                        let on_order = cb_factory(ctx, player, Msg::PlayerOrder);
                        let on_color = cb_factory(ctx, player, Msg::PlayerColor);
                        
                        let on_sound = {
                            let cb = ctx.link().callback(Msg::PlayerSound);
                            let player = player.clone();
                            Callback::from(move |event: Event| {

                                if let Some(input) = event.target_dyn_into::<HtmlSelectElement>() {
                                    // log(&format!("Input: {:#?}", input.value()));
                                    cb.emit((player.clone(), input));
                                } else {
                                    error!("failed player sound input");
                                }
                            })
                        };
                        let on_avatar = {
                            let cb = ctx.link().callback(Msg::PlayerAvatar);
                            let player = player.clone();
                            Callback::from(move |event: Event| {

                                if let Some(input) = event.target_dyn_into::<HtmlSelectElement>() {
                                    // log(&format!("Input: {:#?}", input.value()));
                                    cb.emit((player.clone(), input));
                                } else {
                                    error!("failed player sound input");
                                }
                            })
                        };

                        let on_save = {
                            let cb = ctx.link().callback(Msg::SavePlayer);
                            let player = player.clone();
                            Callback::from(move |_| {
                                cb.emit(player.clone());
                            })
                        };

                        html! {
                            <tr>
                                <td><input class="input" type="text" oninput={on_name} value={player.name.clone()}/></td>
                                <td><input class="input" type="number" oninput={on_order} value={player.order.to_string()}/></td>
                                <td><input class="input" type="color" oninput={on_color} value={player.color.clone()}/></td>
                                <td><div class="select">
                                    <select onchange={on_sound}>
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
                                    <select onchange={on_avatar}>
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
                                <td><button class="button" onclick={on_save}>{"Save"}</button></td>
                            </tr>
                        }
                    })}
                        <tr>
                            <td></td>
                            <td></td>
                            <td></td>
                            <td></td>
                            <td></td>
                            <td><button class="button" onclick={on_new_player}>{"New"}</button></td>
                        </tr>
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

                        let oninput = {
                            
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
                        <tr>
                            <td></td>
                            <td></td>
                            <td></td>
                            <td><button class="button" onclick={on_new_game}>{"New"}</button></td>
                        </tr>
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
                self.changed_games = self.games.clone().into_iter().collect();
                self.changed_players = self.players.clone().into_iter().collect();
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
            Msg::GameNameInput((game, input)) => {

                match self.changed_games.take(&game) {
                    Some(mut changed_game) => {
                        changed_game.name = input.value();
                        self.changed_games.insert(changed_game);
                    },
                    None => {
                        error!("No input for game: {:#?}", game)
                    }
                
                }
                false
            }
            Msg::GamePlayerInput((game, (player, input))) => {

                match (self.changed_games.take(&game), input.checked()) {
                    (Some(mut changed_game), true) => {
                        changed_game.players.push(player.clone());
                        self.changed_games.insert(changed_game);
                    },
                    (Some(mut changed_game), false) => {
                        changed_game.players.retain(|p| p != &player);
                        self.changed_games.insert(changed_game);
                    },
                    (None, _) => {
                        error!("No input for game: {:#?}", game);
                    }
                }
                false
            }
            Msg::SaveGame(game) => {
                
                match self.changed_games.get(&game) {
                    Some(changed_game) => {
                        let changed_game = changed_game.clone();
                        spawn_local(async move {
                            match change_game(&changed_game).await {
                                Ok(_) => {},
                                Err(e) => error!("Error while changing game: {e}"),
                            }
                        });


                    },
                    None => {
                        error!("No input for game: {:#?}", game);
                    }
                }
                false
            }
            Msg::PlayerName((player, input)) => {
                match self.changed_players.take(&player) {
                    Some(mut changed_player) => {
                        changed_player.name = input.value();
                        self.changed_players.insert(changed_player);
                    },
                    None => {
                        error!("No input for player: {:#?}", player);
                    }
                }
                false
            }
            Msg::PlayerOrder((player, input)) => {

                match (self.changed_players.take(&player), input.value().parse::<usize>()) {
                    (Some(mut changed_player), Ok(order)) => {
                        changed_player.order = order;
                        self.changed_players.insert(changed_player);
                    },
                    (Some(changed_player), Err(e)) => {
                        error!("Error while parsing order: {e}");
                        self.changed_players.insert(changed_player);
                    },
                    (None, _) => {
                        error!("No input for player: {:#?}", player);
                    }
                }
                false
            }
            Msg::PlayerColor((player, input)) => {
                // info!("Color: {:#?}", input.value());
                match self.changed_players.take(&player) {
                    Some(mut changed_player) => {
                        changed_player.color = input.value();
                        self.changed_players.insert(changed_player);
                    },
                    None => {
                        error!("No input for player: {:#?}", player);
                    }
                }
                false
            }
            Msg::PlayerSound((player, input)) => {
                match self.changed_players.take(&player) {
                    Some(mut changed_player) => {
                        changed_player.sound = input.value();
                        self.changed_players.insert(changed_player);
                    },
                    None => {
                        error!("No input for player: {:#?}", player);
                    }
                }
                false
            }
            Msg::PlayerAvatar((player, input)) => {
                match self.changed_players.take(&player) {
                    Some(mut changed_player) => {
                        changed_player.avatar = input.value();
                        self.changed_players.insert(changed_player);
                    },
                    None => {
                        error!("No input for player: {:#?}", player);
                    }
                }
                false
            }
            Msg::SavePlayer(player) => {

                match self.changed_players.get(&player) {
                    Some(changed_player) => {

                        let changed_player = changed_player.clone();
                        spawn_local(async move {
                            match change_player(&changed_player).await {
                                Ok(_) => {},
                                Err(e) => error!("Error while changing player: {e}"),
                            }
                        });
                    },
                    None => {
                        error!("No input for player: {:#?}", player);
                    }
                }
                false
            }
            Msg::NewPlayer => {
                spawn_local(async move {
                    match create_new_player().await {
                        Ok(_) => {},
                        Err(e) => error!("Error while creating new player: {e}"),
                    }
                });
                false
            }
            Msg::NewGame => {
                spawn_local(async move {
                    match create_new_game().await {
                        Ok(_) => {},
                        Err(e) => error!("Error while creating new game: {e}"),
                    }
                });
                false
            }
        }
    }
}

