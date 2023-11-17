use crate::{prelude::*, pages::background, ws_handler::WsHandler};
use yew::{prelude::*, platform::spawn_local};
use nq_logic::{logic::api_links::*, db_items::*};
use charming::{component::{Axis, Title, Legend}, element::{AxisType, Label, LineStyle, LineStyleType}, series::Line, Chart, WasmRenderer, theme::Theme};

use super::background::add_background;

//TODO render in own thread

pub struct Statistics {
    #[allow(dead_code)]
    ws: WsHandler,
}

pub enum Msg {
    UpdateScore((ActiveGame, Vec<ActiveScore>)),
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

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::UpdateScore((game, scores)) => {
                self.draw_chart(game, scores);
                false
            }
            Msg::Refresh => {
                let callback = ctx.link().callback(|msg| -> Self::Message {
                    msg
                });
                spawn_local(async move {
                    match get_game().await {
                        Ok(game) => {
                            match game {
                                Some(game) => {
                                    match get_scores().await {
                                        Ok(scores) => 
                                            callback.emit(Msg::UpdateScore((game, scores))),
                                        Err(err) => {
                                            error!("Get Scores: {err}");
                                            callback.emit(Msg::Refresh);
                                        }
                                    }
                                }
                                None => {
                                    error!("No Game");
                                    callback.emit(Msg::Refresh);
                                }
                            }
                        }
                        Err(err) => {
                            error!("Get Game : {err}");
                            callback.emit(Msg::Refresh);
                        }
                    };
                });
                false
            }
        }
    }

    fn view(&self, _: &Context<Self>) -> Html {

        let chart = html! {
            <div id="chart" style="background-color: white"></div>
        };

        add_background(chart, false)
    }

}

impl Statistics {

    fn draw_chart(&self, game: ActiveGame, scores: Vec<ActiveScore>) {

        let chart = Chart::new()
        .title(Title::new().text("Score Chart"))
        .x_axis(
            Axis::new()
            .show(false)
            // .type_(AxisType::Value)
            .data(vec!["1", "2", "3", "4", "5", "6", "7"])
                // .type_(AxisType::Time)
                // .data(vec!["2023-11-01T08:00:00Z", "2023-11-01T09:00:00Z", "2023-11-01T10:00:00Z"])
                // .data(vec!["10:00", "2", "3", "4", "5", "6", "7"]),
        )
        .y_axis(Axis::new().type_(AxisType::Value))
        .legend(Legend::new().data(vec!["name"]).show(true))
        // .series(Line::new().id("ID").label(Label::new().show(true)).data(vec![135, 147, 260, 150, 230, 224, 218]))
        .series(Line::new().data(vec![150, 230, 224, 218, 135, 147, 260]).name("name"));

        //TODO get size from div
        let renderer = WasmRenderer::new(600, 400);
        // .theme(Theme::Chalk);
        renderer.render("chart", &chart).unwrap();

        //TODO callback?
    }
}
