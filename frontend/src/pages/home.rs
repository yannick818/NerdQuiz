use yew::prelude::*;
use yew_router::Routable;

use crate::link::Link;
pub use link;

struct Selection {
    path: Link,
    name: &'static str,
}

#[function_component]
pub fn HomeComp() -> Html {
    let links: [Selection; 2] = [
        Selection {
            path: Link::Buzzer,
            name: "Buzzer",
        },
        Selection {
            path: Link::Timings,
            name: "Timings",
        },
    ];

    html! {


        <section class="hero is-fullheight nqBackground">
            <figure class="container image">
                <img src="/images/NqLogo.png" alt=""/>
            </figure>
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
            // <div></div>

            // <div class="footer"></div>
        </section>


    }
}
