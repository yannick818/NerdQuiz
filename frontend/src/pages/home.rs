use yew::prelude::*;
use yew_router::Routable;

pub use link;
use crate::link::Link;

struct Selection {
    path: Link,
    name: &'static str,
}

#[function_component]
pub fn HomeComp() -> Html {

    let links : [Selection; 2] = [
        Selection{path: Link::Buzzer, name:"Buzzer"},
        Selection{path: Link::Timings, name:"Timings"},
    ];

    html! {
        <ul>
            { 
                links.iter().map(|link| {
                    html! {
                        <li>
                            <a href={link.path.to_path()}>{link.name}</a>
                        </li>
                    }
                } ).collect::<Html>()
            }
        </ul>
    }
}
