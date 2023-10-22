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
    let links: [Selection; 3] = [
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
    ];

    let chooser = html! {
        <div class="hero container buttons">
            {
                links.iter().map(|link| {
                    html! {
                        <a class="button is-large is-fullwidth is-bold has-text-weight-bold"
                            href={link.path.to_path()}>{link.name}</a>
                    }
                } ).collect::<Html>()
            }
        </div>
    };
    add_background(chooser)
}
