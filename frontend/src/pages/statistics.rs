use std::collections::HashMap;

use crate::{prelude::*, ws_handler::WsHandler, element::{background::*, leaderboard::create_leaderboard}};
use yew::{prelude::*, platform::spawn_local};
use nq_logic::{logic::api_links::*, db_items::*};
use charming::{component::*, element::*, series::{Line, Bar}, Chart, WasmRenderer};



//TODO render in own thread
//TODO impl Into traits for data

pub struct Statistics {
    #[allow(dead_code)]
    ws: WsHandler,
    game: Option<ActiveGame>,
    scores: Vec<ActiveScore>,
}

pub enum Msg {
    UpdateScore((ActiveGame, Vec<ActiveScore>)),
    DrawChart,
    Refresh,
}

impl Component for Statistics {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        ctx.link().send_message(Msg::Refresh);
        Self {
            ws: WsHandler::new(ApiLink::WSScore, ctx.link().callback(|_| Msg::Refresh)),
            game: None,
            scores: Vec::new(),
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        // info!("Update");
        match msg {
            Msg::UpdateScore((game, scores)) => {
                info!("Update Score");
                //TODO spawn thread
                self.game = Some(game);
                self.scores = scores;

                //TODO shitty update, draw order state thing...
                ctx.link().send_future(async move {
                    Msg::DrawChart
                });
                // this wont work because its sent before the view update
                // ctx.link().send_message(msg)
                true
            }
            Msg::DrawChart => {
                info!("Draw Chart");
                self.draw_ratings();
                self.draw_chart();
                true
            }
            Msg::Refresh => {
                info!("Refresh");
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
        
        info!("view");
        let chart = html! {

            match self.game {
                Some(ref game) => {

                    html! {
                        <div class="container">
                            { create_leaderboard(game, &self.scores) } 
                            <div class="content">
                                <div id="chart" style="background-color: white"></div>
                            </div>
                            <div class="content">
                                <div id="rating" style="background-color: white"></div>
                            </div>
                        </div>
                    }
                }
                None => {
                    html!{<div>{"Loading..."}</div>}
                }
            
            }
        };


        add_background(chart, false)
    }

}

impl Statistics {

    fn draw_ratings(&self) {

        let rating_data = cal_ratings(&self.game.clone().unwrap(), &self.scores);

        let chart = Chart::new()
        .title(Title::new().text("Right / Wrong Ratio"))
        .x_axis(
            Axis::new()
            .type_(AxisType::Category)
            .data(rating_data.player.iter().map(|p| p.name.clone()).collect())
        )
        .y_axis(Axis::new().type_(AxisType::Value))
        .series(
                Bar::new()
                .data(rating_data.rating)
                // .item_style(ItemStyle::new().color(color.clone()))
                // .item_style(ItemStyle::new().color(color))
                //TODO color by player
                .color_by(ColorBy::Data)
                // .line_style(LineStyle::new().color(rating_data.player.iter().map(|p| p.color).collect::<Vec<_>>()))  
        );

        //TODO get size from div
        let renderer = WasmRenderer::new(600, 400);
        // .theme(Theme::Chalk);
        renderer.render("rating", &chart).unwrap();

        //TODO callback?

    }

    fn draw_chart(&mut self) {

        //TODO refactor this
        let chart_data = cal_chart(&self.game.clone().unwrap(), &mut self.scores);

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
        //TODO right color for tooltip
        .tooltip(Tooltip::new().trigger(Trigger::Axis))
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

struct RatingData {
    player: Vec<ActivePlayer>,
    rating: Vec<f64>,
}

fn cal_ratings(game: &ActiveGame, scores: &[ActiveScore]) -> RatingData {
    let mut player = game.players.clone();
    player.sort();

    let rating = player.iter().map(|p| {

        let right = scores.iter()
        .filter(|s| s.player.name == p.name)
        .filter(|s| s.points > 0)
        .count();
        let wrong = scores.iter()
        .filter(|s| s.player.name == p.name)
        .filter(|s| s.points < 0)
        .count();

        if wrong == 0 {
            right as f64
        } else {
            right as f64 / wrong as f64
        }

    }).collect::<Vec<_>>();

    info!("{:#?}", &rating);

    RatingData { player, rating }
}
struct ChartData {
    names: Vec<String>,
    scores: HashMap<String, (String, Vec<i32>)>, //name, color, cum_scores
    axis: Vec<String>,
}

fn cal_chart(game: &ActiveGame, db_scores: &mut[ActiveScore]) -> ChartData {

    let names = game.players.iter().map(|player| {
        player.name.clone()
    }).collect::<Vec<_>>();

    db_scores.sort();
    let db_scores: &[ActiveScore] = db_scores;

    let mut scores = game.players.iter().map(|player| {
        let name = player.name.clone();
        let color = player.color.clone();
        (name, (color, vec![0]))
    }).collect::<HashMap<String,(String, Vec<i32>)>>();

    //TODO combine same timestamps
    db_scores.iter().for_each(|score| {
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