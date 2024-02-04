use crate::{link::Link, prelude::*, ws_handler::WsHandler};
use nq_logic::{
    db_items::*,
    logic::{api_links::*, timestamp::Timestamp},
};
use wasm_bindgen::prelude::*;
use yew::{platform::spawn_local, prelude::*};

pub enum Msg {}

#[derive(PartialEq, Clone)]
pub enum Typ {
    Buzzer,
    Note,
}

#[derive(Properties, PartialEq, Clone)]
pub struct Probs {
    pub player: SavedPlayer,
    pub typ: Typ,
}

pub struct PlayerBar {
    player: SavedPlayer,
    typ: Typ,
}

impl Component for PlayerBar {
    type Message = Msg;
    type Properties = Probs;

    fn create(ctx: &Context<Self>) -> Self {
        Self {
            player: ctx.props().player.clone(),
            typ: ctx.props().typ.clone(),
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let name = self.player.name.clone();
        let color = self.player.color.clone();

        html! {
            <div>
                <div style="position: absolute; z-index: 1; width: 100%; margin-top: 0.5rem">
                    <div style="display: flex; color: white; flex-direction: row; justify-content: space-around;">
                        <span class="icon-text">
                            <span class="icon">
                                <img src="icons/person.svg"/>
                            </span>
                            <span>{name}</span>
                        </span>
                        // <span class="icon-text" {onclick}>
                        //     <span class="icon">
                        //         <img src="icons/delete.svg"/>
                        //     </span>
                        //     <span>{"Delete"}</span>
                        // </span>
                        <a href={Link::Nerdquiz.route()} style="color: white">
                            <span class="icon-text">
                                <span class="icon">
                                    <img src="icons/home.svg"/>
                                </span>
                                <span>{"Home"}</span>
                            </span>
                        </a>
                    </div>
                </div>
            </div>
        }
    }
}
