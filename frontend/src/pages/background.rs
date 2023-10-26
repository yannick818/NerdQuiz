use yew::prelude::*;

pub fn add_background(child: Html) -> Html {
    html! {

        <section class="hero is-fullheight nqBackground">
            <dev class="hero-body">
                <figure class="image">
                    <img src="/images/NqLogo.png" alt="NqLogo"/>
                </figure>
                {child}
                // <div></div>
                // <div class="footer"></div>
            </dev>
        </section>

    }
}
