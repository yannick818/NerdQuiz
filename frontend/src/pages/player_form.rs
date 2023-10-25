use yew::prelude::*;

use crate::link::Link;
use crate::pages::background::*;
use enum_iterator::*;
use nq_logic::logic::player::Player;

// use random_color::{Color, Luminosity, RandomColor};

#[function_component]
pub fn PlayerForm() -> Html {
    // let color = RandomColor::new().to_hex();

    let form = html! {
        <div class="hero container buttons">

        { all::<Player>().map(|player| {
                html! {
                    <a class="button is-large is-fullwidth is-bold has-text-weight-bold"
                        href={build_link(&player)}>{player.name()}
                    </a>
                }
            } ).collect::<Html>()
        }
        </div>

    };
    add_background(form)
}

fn build_link(player: &Player) -> String {
    Link::Buzzer {
        name: player.name().to_string(),
    }
    .route()
}
