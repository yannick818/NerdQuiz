use yew::prelude::*;

use crate::link::Link;

pub fn add_background(child: Html, show_img: bool) -> Html {
    let img = if show_img {
        html! {
            <figure class="image block" style="max-width: 80%;">
                <img src="/images/TTLogo.png" alt="NqLogo"/>
                // <img src="/images/NqLogo.png" alt="NqLogo"/>
            </figure>
        }
    } else {
        html! {}
    };

    html! {

        <section class="hero is-fullheight nqBackground">
            <dev class="hero-body">
                {img}
                {child}
            </dev>
            <a href={Link::Nerdquiz.route()} class="home">
                <span class="icon is-large">
                    <img src="icons/home.svg"/>
                </span>
            </a>
        </section>

    }
}
