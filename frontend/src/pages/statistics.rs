use std::collections::HashMap;

use crate::{prelude::*, ws_handler::WsHandler, element::background::*};
use yew::{prelude::*, platform::spawn_local};
use nq_logic::{logic::api_links::*, db_items::*};
use charming::{component::*, element::*, series::{Line, Bar, Pie}, Chart, WasmRenderer, datatype::DataPointItem};


//TODO render in own thread
//TODO impl Into traits for data
//TODO remove notes
//TODO bar diagramm point sum
//TODO how to zoom brave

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
                self.draw_bar();
                self.draw_ratings();
                self.draw_pie();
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
                            <h1 class="title is-1">{&game.name}</h1>
                            <div class="content">
                                <div id="bar" style="background-color: white"></div>
                            </div>
                            <div class="content">
                                <div id="pie" style="background-color: white"></div>
                            </div>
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

    fn draw_pie(&self) {

        let pie_data = cal_pie(&self.game.clone().unwrap(), &self.scores);

        let chart = Chart::new()
        .title(
            Title::new()
            .text("Sum of Scores")
            .left("center")
        )
        .tooltip(Tooltip::new().trigger(Trigger::Item))
        .series(
            Pie::new()
            // .rose_type(PieRoseType::Radius)
            .data(pie_data.points)
        );

        //TODO get size from div
        let renderer = WasmRenderer::new(600, 400);
        // .theme(Theme::Chalk);
        renderer.render("pie", &chart).unwrap();

        //TODO callback?

    }

    fn draw_bar(&self) {

        let bar_data = cal_bar(&self.game.clone().unwrap(), &self.scores);

        let chart = Chart::new()
        .title(
            Title::new()
            .text("Leaderboard")
            .left("center")
        )
        .y_axis(
            Axis::new()
            .type_(AxisType::Category)
            .data(bar_data.players)
        )
        .x_axis(Axis::new().type_(AxisType::Value))
        .tooltip(Tooltip::new().trigger(Trigger::Axis))
        .series(
            Bar::new()
            .data(bar_data.points)
        );

        //TODO get size from div
        let renderer = WasmRenderer::new(600, 400);
        // .theme(Theme::Chalk);
        renderer.render("bar", &chart).unwrap();

        //TODO callback?

    }

    fn draw_ratings(&self) {

        let rating_data = cal_ratings(&self.game.clone().unwrap(), &self.scores);

        let chart = Chart::new()
        .title(
            Title::new()
            .text("Right / Wrong Ratio")
            .left("center")
        )
        .x_axis(
            Axis::new()
            .type_(AxisType::Category)
            .data(rating_data.player.iter().map(|p| p.name.clone()).collect())
        )
        .y_axis(Axis::new().type_(AxisType::Value))
        .tooltip(Tooltip::new().trigger(Trigger::Axis))
        .series(
            Bar::new()
            .data(rating_data.rating)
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

        // info!("{:#?}", &chart_data);

        let chart = Chart::new()
        .title(
            Title::new()
            .text("Score History")
            .left("center")
        )
        .x_axis(
            Axis::new()
            // .show(false)
            .type_(AxisType::Category)
            // .type_(AxisType::Value)
            .data(chart_data.axis)
        )
        .y_axis(Axis::new().type_(AxisType::Value))
        .tooltip(Tooltip::new().trigger(Trigger::Axis))
        .legend(
            Legend::new()
            .data(chart_data.names)
            .show(true)
            .top("bottom")
        );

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

struct BarData {
    players: Vec<String>,
    points: Vec<DataPointItem>,
}

fn cal_bar(game: &ActiveGame, scores: &[ActiveScore]) -> BarData {

    let mut points = game.players.iter().map(|player| {

        let name = player.name.clone();
        let color = player.color.clone();
        let sum = scores.iter()
        .filter(|s| s.player.name == player.name)
        .fold(0, |acc, s| acc + s.points);
        

        let item = DataPointItem::new(sum)
        .name(name.clone())
        .item_style(ItemStyle::new().color(color));

        ((name, item), sum)
        
    }).collect::<Vec<_>>();

    points.sort_by(|a, b| {
        a.1.cmp(&b.1)
    });

    let ((players, points), _): ((Vec<String> , Vec<DataPointItem>), Vec<i32>) = points.into_iter().unzip();
   
    BarData {players, points}
}
struct PieData {
    points: Vec<DataPointItem>,
}

fn cal_pie(game: &ActiveGame, scores: &[ActiveScore]) -> PieData {

    let points = game.players.iter().map(|player| {

        let name = player.name.clone();
        let color = player.color.clone();
        let sum = scores.iter()
        .filter(|s| s.player.name == player.name)
        .fold(0, |acc, s| acc + s.points)
        .max(0);
        

        DataPointItem::new(sum)
        .name(name)
        .item_style(ItemStyle::new().color(color))
        
    }).collect::<Vec<_>>();


    PieData { points }
}

struct RatingData {
    player: Vec<ActivePlayer>,
    rating: Vec<DataPointItem>,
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

    // info!("{:#?}", &rating);

    let rating = rating.into_iter().enumerate().map(|(i, r)| {
        DataPointItem::new(r).item_style(ItemStyle::new().color(player[i].color.clone()))
    }).collect::<Vec<_>>();

    RatingData { player, rating }
}

#[derive(Debug)]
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

    //TODO combine same timestamps/notes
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

    let mut axis = db_scores.iter().map(|score| {
        score.note.clone()
    }).collect::<Vec<_>>();

    axis.insert(0, "Start".to_string());

    ChartData{names, scores, axis}
}