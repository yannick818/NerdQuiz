use crate::link::Link;
use nq_logic::db_items::*;
use yew::prelude::*;

pub enum Msg {}

#[derive(PartialEq, Clone)]
pub enum Typ {
    Buzzer,
    Note,
    Incognito,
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

//TODO notification for point change

#[macro_export]
macro_rules! create_icon {
    // no links
    ($icon:expr, $name:expr) => {
        {
            html! {
                <span class="icon-text" style="align-items: center">
                    <span class="icon is-large">
                        <img src={$icon}/>
                    </span>
                    <span style="font-size: x-large">{$name}</span>
                </span>
            }
        }
    };

    // with onclick event
    ($icon:expr, $name:expr, None, $onclick:expr) => {
        {
            let cb = $onclick;
            html! {
                <span class="icon-text" style="align-items: center" onclick={cb}>
                    <span class="icon is-large">
                        <img src={$icon}/>
                    </span>
                    <span style="font-size: x-large">{$name}</span>
                </span>
            }
        }
    };

    // with link
    ($icon:expr, $name:expr, $link:expr, $font_color:expr) => {
        {
            let link = $link;
            let style = format!("color: {}", $font_color);
            html! {
                <a href={link} {style}>
                    <span class="icon-text" style="align-items: center">
                        <span class="icon is-large">
                            <img src={$icon}/>
                        </span>
                        <span style="font-size: x-large">{$name}</span>
                    </span>
                </a>
            }
        }
    };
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
        let font_color = self.player.cal_font_color();
        let style = format!("display: flex; color: {}; flex-direction: row; justify-content: space-around; background-color: {}", font_color, color);
        let navi = match self.typ {
            Typ::Buzzer => {
                let note = Link::Note { name: name.clone() }.route();
                let incognito = Link::Incognito { name: name.clone() }.route();
                html! {
                    <>
                        {create_icon!("icons/pencil.svg", "Note", note, font_color)}
                        {create_icon!("icons/incognito.svg", "Incognito", incognito, font_color)}
                    </>
                }
            }
            Typ::Note => {
                let buzzer = Link::Buzzer { name: name.clone() }.route();
                let incognito = Link::Incognito { name: name.clone() }.route();
                html! {
                    <>
                        {create_icon!("icons/bell.svg", "Buzzer", buzzer, font_color)}
                        {create_icon!("icons/incognito.svg", "Incognito", incognito, font_color)}
                    </>
                }
            }
            Typ::Incognito => {
                let buzzer = Link::Buzzer { name: name.clone() }.route();
                let note = Link::Note { name: name.clone() }.route();
                html! {
                    <>
                        {create_icon!("icons/bell.svg", "Buzzer", buzzer, font_color)}
                        {create_icon!("icons/pencil.svg", "Note", note, font_color)}
                    </>
                }
            }
        };
        html! {
            <div>
                <div style={style.clone()}>
                    {create_icon!("icons/person.svg", &name)}
                    {create_icon!("icons/home.svg", "Home", Link::Nerdquiz.route(), font_color)}
                </div>
                <div style={style}>
                    {navi}
                </div>
            </div>
        }
    }
}
