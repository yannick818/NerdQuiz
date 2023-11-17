use std::collections::HashMap;

use crate::{prelude::*, ws_handler::WsHandler, element::background::*};
use yew::{prelude::*, platform::spawn_local};
use nq_logic::{logic::api_links::*, db_items::*};
use charming::{component::*, element::*, series::Line, Chart, WasmRenderer};



//TODO render in own thread
//TODO show sum of scores
//TODO KD rate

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
                //TODO spawn thread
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

        let chart_data = cal_chart(game, scores);

        let chart = Chart::new()
        // .title(Title::new().text("Score Chart"))
        .x_axis(
            Axis::new()
            // .show(false)
            .type_(AxisType::Category)
            // .type_(AxisType::Value)
            .data(chart_data.axis)
        )
        .y_axis(Axis::new().type_(AxisType::Value))
        .legend(Legend::new().data(chart_data.names).show(true));

        let chart = chart_data.scores.into_iter()
        .fold(chart, |acc_chart, (name, (color, scores))| {
            acc_chart.series(
                Line::new()
                .data(scores)
                .name(name)
                .item_style(ItemStyle::new().color(color.clone()))
                .line_style(LineStyle::new().color(color))  
            )
        });

        //TODO get size from div
        let renderer = WasmRenderer::new(600, 400);
        // .theme(Theme::Chalk);
        renderer.render("chart", &chart).unwrap();

        //TODO callback?
    }


}

struct ChartData {
    names: Vec<String>,
    scores: HashMap<String, (String, Vec<i32>)>, //name, color, cum_scores
    axis: Vec<String>,
}

fn cal_chart(game: ActiveGame, mut db_scores: Vec<ActiveScore>) -> ChartData {

    let names = game.players.iter().map(|player| {
        player.name.clone()
    }).collect::<Vec<_>>();

    db_scores.sort();

    let mut scores = game.players.into_iter().map(|player| {
        let name = player.name;
        let color = player.color;
        (name, (color, vec![0]))
    }).collect::<HashMap<String,(String, Vec<i32>)>>();

    //TODO combine same timestamps
    db_scores.into_iter().for_each(|score| {
        scores.iter_mut().for_each(|(name, (_, vec))| {
            if name == &score.player.name {
                vec.push(vec.last().unwrap() + score.points);
            } else {
                vec.push(*vec.last().unwrap());
            }
        });
    });

    // info!("{:#?}", &scores);

    let axis = (1..scores.values().len()).map(|i| {
        i.to_string()
    }).collect();

    ChartData{names, scores, axis}
}