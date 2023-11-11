use crate::prelude::*;
use yew::prelude::*;
use charming::{component::{Axis, Title}, element::AxisType, series::Line, Chart, WasmRenderer};

pub struct Statistics {}

impl Component for Statistics {
    type Message = ();
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        ctx.link().send_message(());
        Self {}
    }

    fn update(&mut self, _: &Context<Self>, _: Self::Message) -> bool {
        info!("Statistics update...");
        let chart = Chart::new()
        .title(Title::new().text("Demo: Yew + Charming"))
        .x_axis(
            Axis::new()
                .type_(AxisType::Category)
                .data(vec!["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]),
        )
        .y_axis(Axis::new().type_(AxisType::Value))
        .series(Line::new().data(vec![150, 230, 224, 218, 135, 147, 260]));

        let renderer = WasmRenderer::new(600, 400);
        renderer.render("chart", &chart).unwrap();
        info!("Statistics update done");
        true
    }

    fn view(&self, _: &Context<Self>) -> Html {
    
    // async move {
    //     renderer.render("chart", &chart).unwrap();
    //     Ok(())
    // }
    //     let hctx = use_context();

    //     let f = yew_hooks::use_async::<_, _, ()>({

    //     });
        
    //     use_effect_with_deps(move |_| {
    //         f.run();
    //         || ()
    //     }, ());
    
        html! {
            <div id="chart"></div>
        }
    }

}
