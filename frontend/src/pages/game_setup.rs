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
use std::collections::HashMap;

use yew::{
    prelude::*,
    platform::spawn_local
};

//TODO create player or game
//TODO audio and avatar preview

//TODO get input instantly
type GameSettings = (Option<HtmlInputElement>, HashMap<ActivePlayer, Option<HtmlInputElement>>);
type PlayerSettings = [Option<HtmlInputElement>; 5];

pub struct SetupComp {
    players: Vec<ActivePlayer>,
    games: Vec<ActiveGame>,
    active_game: Option<ActiveGame>,
    sounds: Vec<String>,
    avatars: Vec<String>,
    #[allow(dead_code)]
    ws: WsHandler,
    game_settings: HashMap<ActiveGame, GameSettings>,
    player_settings: HashMap<ActivePlayer, PlayerSettings>,

}

pub enum Msg {
    SaveInfos(GameSetup),
    Refresh,

    SetActive(ActiveGame),

    GameNameInput((ActiveGame, HtmlInputElement)),
    GamePlayerInput((ActiveGame, (ActivePlayer, HtmlInputElement))),
    SaveGame(ActiveGame),

    PlayerName((ActivePlayer, HtmlInputElement)),
    PlayerOrder((ActivePlayer, HtmlInputElement)),
    PlayerColor((ActivePlayer, HtmlInputElement)),
    PlayerSound((ActivePlayer, HtmlSelectElement)),
    PlayerAvatar((ActivePlayer, HtmlSelectElement)),
    SavePlayer(ActivePlayer),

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
            player_settings: HashMap::new(),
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
                        <th>{"Save"}</th>
                    </tr>
                    </thead>
                    <tbody>
                    {for self.players.iter().map(|player| {

                        fn cb_factory<M>(ctx: &Context<SetupComp>, player: &ActivePlayer, msg: M) -> Callback<InputEvent> 
                            where M: Fn((ActivePlayer, HtmlInputElement)) -> Msg + 'static {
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
                        // let on_avatar = cb_factory(ctx, player, Msg::PlayerAvatar);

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
                                <td><button class="button" onclick={on_save}>{"Save"}</button></td>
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
                //init with already active players
                self.game_settings = self.games.iter()
                .map(|game| {
                    let players = game.players.iter().map(|player| {
                        (player.clone(), None)
                    }).collect();
                    (game.clone(), (None, players))
                })
                .collect();
                self.player_settings = self.players.iter().map(|player| {
                    let settings = [None, None, None, None, None];
                    (player.clone(), settings)
                }).collect();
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
                
                match self.game_settings.get_mut(&game) {
                    Some((name_input, players_input)) => {
                        if let Some(name_input) = name_input {
                            game.name = name_input.value();
                        }
                        
                        // info!("Save Game: {:#?}", game);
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
                        error!("No input for game: {:#?}", game);
                    }
                }
                false
            }
            Msg::PlayerName((player, input)) => {
                self.save_player(player, 0, input);
                false
            }
            Msg::PlayerOrder((player, input)) => {
                self.save_player(player, 1, input);
                false
            }
            Msg::PlayerColor((player, input)) => {
                self.save_player(player, 2, input);
                false
            }
            Msg::PlayerSound((player, input)) => {
                // self.save_player(player, 3, input);
                false
            }
            Msg::PlayerAvatar((player, input)) => {
                // self.save_player(player, 4, input);
                false
            }
            Msg::SavePlayer(mut player) => {

                match self.player_settings.get_mut(&player) {
                    Some(settings) => {
                        player.name = settings[0].as_ref().map(|input| input.value()).unwrap_or(player.name);
                        player.order = settings[1].as_ref().map(|input| input.value().parse::<usize>()).unwrap_or(Ok(player.order)).unwrap_or(player.order);
                        player.color = settings[2].as_ref().map(|input| input.value()).unwrap_or(player.color);
                        player.sound = settings[3].as_ref().map(|input| input.value()).unwrap_or(player.sound);
                        player.avatar = settings[4].as_ref().map(|input| input.value()).unwrap_or(player.avatar);

                        spawn_local(async move {
                            match change_player(&player).await {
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
        }
    }
}

impl SetupComp {
    fn save_player(&mut self, player: ActivePlayer, index: usize, input: HtmlInputElement) {
        match self.player_settings.get_mut(&player) {
            Some(settings) => {
                settings[index] = Some(input);
            },
            None => {
                error!("No input for player: {:#?}", player);
            }
        }
    }

}
