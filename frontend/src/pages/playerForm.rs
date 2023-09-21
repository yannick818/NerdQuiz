use yew::prelude::*;

use crate::pages::background::*;

#[function_component]
pub fn PlayerForm() -> Html {
    let form = html! {

    //     <section class="hero is-fullheight nqBackground">
    //         <figure class="container image">
    //             <img src="/images/NqLogo.png" alt=""/>
    //         </figure>
    //         <div class="hero container buttons">
    //             {
    //                 links.iter().map(|link| {
    //                     html! {
    //                         <a class="button is-large is-fullwidth is-bold has-text-weight-bold"
    //                             href={link.path.to_path()}>{link.name}</a>
    //                     }
    //                 } ).collect::<Html>()
    //             }

    //         </div>
    //         // <div></div>

    //         // <div class="footer"></div>
    //     </section>
    };
    add_background(form)
}
