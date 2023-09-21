use yew::prelude::*;

pub fn add_background(child: Html) -> Html {
    html! {

        <section class="hero is-fullheight nqBackground">
            <figure class="container image">
                <img src="/images/NqLogo.png" alt=""/>
            </figure>
            {child}
            // <div></div>
            // <div class="footer"></div>
        </section>

    }
}
