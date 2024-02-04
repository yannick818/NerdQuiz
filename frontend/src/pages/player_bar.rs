use crate::{link::Link, prelude::*};
use nq_logic::db_items::*;
use yew::prelude::*;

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

pub fn create_icon(icon: String, name: &str, link: Option<String>) -> Html {
    let icon = html! {
        <span class="icon-text" style="align-items: center">
            <span class="icon is-large">
                <img src={icon}/>
            </span>
            <span style="font-size: x-large">{name}</span>
        </span>
    };
    match link {
        Some(link) => {
            html! {
                <a href={link} style="color: white">
                    {icon}
                </a>
            }
        }
        None => {
            html! {
                {icon}
            }
        }
    }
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

    fn view(&self, _ctx: &Context<Self>) -> Html {
        let name = self.player.name.clone();
        let color = self.player.color.clone();
        let style = format!("display: flex; color: white; flex-direction: row; justify-content: space-around; background-color: {}", color);
        let navi = match self.typ {
            Typ::Buzzer => {
                let link = Link::Note { name: name.clone() }.route();
                html! {
                    {create_icon("icons/pencil.svg".into(), "Note", Some(link))}
                }
            }
            Typ::Note => {
                let link = Link::Buzzer { name: name.clone() }.route();
                html! {
                    {create_icon("icons/bell.svg".into(), "Buzzer", Some(link))}
                }
            }
        };
        html! {
            <div>
                <div style={style.clone()}>
                    {create_icon("icons/person.svg".into(), &name, None)}
                    {create_icon("icons/home.svg".into(), "Home", Some(Link::Nerdquiz.route()))}
                </div>
                <div style={style}>
                    {navi}
                </div>
            </div>
        }
    }
}
