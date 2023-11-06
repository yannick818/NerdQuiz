use yew::prelude::*;

//TODO Home Button

pub fn add_background(child: Html, show_img: bool) -> Html {
    let img = if show_img {
        html! {
            <figure class="image">
                <img src="/images/NqLogo.png" alt="NqLogo"/>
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
                // <div></div>
                // <div class="footer"></div>
            </dev>
        </section>

    }
}
