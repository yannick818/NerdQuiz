use yew::prelude::*;
use yew_router::Routable;

use crate::link::Link;
use crate::pages::background::*;

struct Selection {
    path: Link,
    name: &'static str,
}

#[function_component]
pub fn HomeComp() -> Html {
    //TODO selection depending of display size: admin or player view
    let links: [Selection; 4] = [
        Selection {
            path: Link::PlayerForm,
            name: "Buzzer",
        },
        Selection {
            path: Link::BuzzerQueue,
            name: "Buzzer Queue",
        },
        Selection {
            path: Link::Timings,
            name: "Timings",
        },
        Selection {
            path: Link::ScoreBoard,
            name: "Score Board",
        },
    ];

    let chooser = html! {
        <div class="buttons are-medium is-centered">
            {
                links.iter().map(|link| {
                    html! {
                        <a class="button"
                            href={link.path.to_path()}>{link.name}</a>
                    }
                } ).collect::<Html>()
            }
        </div>
    };
    add_background(chooser, true)
}
