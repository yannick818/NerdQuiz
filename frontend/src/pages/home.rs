use yew::prelude::*;
use yew_router::Routable;

use crate::link::Link;
use crate::element::background::*;
use crate::pages::set_title;

struct Selection {
    path: Link,
    name: &'static str,
    hidden: bool,
}

// TODO Button Icons

#[function_component]
pub fn HomeComp() -> Html {

    set_title("Nerdquiz");

    let links = [
        Selection {
            path: Link::PlayerForm,
            name: "Player",
            hidden: false,
        },
        Selection {
            path: Link::AdminBoard,
            name: "Admin View",
            hidden: true,
        },
        Selection {
            path: Link::GuestView,
            name: "Guest View",
            hidden: true,
        },
        Selection {
            path: Link::GameSetup,
            name: "Setup Game",
            hidden: true,
        },
        Selection {
            path: Link::BuzzerQueue,
            name: "Buzzer Queue",
            hidden: true,
        },
        Selection {
            path: Link::Notes,
            name: "User Notes",
            hidden: true,
        },
        Selection {
            path: Link::Statistics,
            name: "Statistics",
            hidden: true,
        },
    ];

    let chooser = html! {
        <div class="buttons are-medium is-centered">
            {
                links.iter().map(|link| {
                    let class = if link.hidden {
                        "button is-hidden-mobile"
                    } else {
                        "button"
                    };
                    
                    html! {
                        <a {class}
                            href={link.path.to_path()}>{link.name}</a>
                    }
                } ).collect::<Html>()
            }
        </div>
    };
    add_background(chooser, true)
}
