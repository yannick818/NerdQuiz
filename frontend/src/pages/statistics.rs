use crate::{prelude::*, pages::background, ws_handler::WsHandler};
use yew::prelude::*;
use nq_logic::{logic::api_links::ApiLink, db_items::*};
use charming::{component::{Axis, Title}, element::AxisType, series::Line, Chart, WasmRenderer, theme::Theme};

use super::background::add_background;

//TODO render in own thread

pub struct Statistics {
    #[allow(dead_code)]
    ws: WsHandler,
}

pub enum Msg {
    UpdateScore((Option<ActiveGame>, Vec<ActiveScore>)),
    Refresh,
}

impl Component for Statistics {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        ctx.link().send_message(Msg::Refresh);
        Self {
            ws: WsHandler::new(ApiLink::WSScore, ctx.link().callback(|_| Msg::Refresh)),
        }
    }

    fn update(&mut self, _: &Context<Self>, msg: Self::Message) -> bool {
        let chart = Chart::new()
        .title(Title::new().text("Demo: Yew + Charming"))
        .x_axis(
            Axis::new()
                .type_(AxisType::Category)
                .data(vec!["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]),
        )
        .y_axis(Axis::new().type_(AxisType::Value))
        .series(Line::new().data(vec![135, 147, 260, 150, 230, 224, 218]))
        .series(Line::new().data(vec![150, 230, 224, 218, 135, 147, 260]));

        //TODO get size from div
        let renderer = WasmRenderer::new(600, 400);
        // .theme(Theme::Chalk);
        renderer.render("chart", &chart).unwrap();
        true
    }

    fn view(&self, _: &Context<Self>) -> Html {

        let chart = html! {
            <div id="chart" style="background-color: black"></div>
        };

        add_background(chart, false)
    }

}
