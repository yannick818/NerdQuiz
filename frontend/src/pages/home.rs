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
        <div class="container buttons">
            <button class="button is-large">{"Hallo"}</button>


        </div>
        </section>

            // <ul>
            //     {
                //         links.iter().map(|link| {
                    //             html! {
                        //                 <li>
                            //                     <a href={link.path.to_path()}>{link.name}</a>
                            //                 </li>
                            //             }
                            //         } ).collect::<Html>()
                                //         }
                                // </ul>


    }
}
