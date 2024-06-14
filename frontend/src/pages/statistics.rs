use std::collections::HashMap;

use crate::{prelude::*, ws_handler::WsHandler, element::background::*};
use web_sys::window;
use yew::{prelude::*, platform::spawn_local};
use nq_logic::{logic::api_links::*, db_items::*};
use charming::{component::*, element::*, series::{Line, Bar, Pie}, Chart, WasmRenderer, datatype::DataPointItem};

use super::set_title;

const TITLE_SIZE: f64 = 30.0;
const FONT_SIZE: f64 = 22.0;
const FONT_WEIGHT: &str = "bold";

pub struct Statistics {
    #[allow(dead_code)]
    ws: WsHandler,
    game: Option<SavedGame>,
    scores: Vec<SavedScore>,
    height: u32,
    width: u32,
}

pub enum Msg {
    UpdateScore((SavedGame, Vec<SavedScore>)),
    DrawChart,
    Refresh,
}

impl Component for Statistics {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {

        set_title("Nerdquiz Statistics");

        let window = window().expect("should have a Window");
        let height = (window.inner_height().unwrap().as_f64().unwrap() * 0.85) as u32;
        let width = (window.inner_width().unwrap().as_f64().unwrap() * 0.85) as u32;
        
        ctx.link().send_message(Msg::Refresh);
        Self {
            ws: WsHandler::new(ApiLink::WSScore, ctx.link().callback(|_| Msg::Refresh)),
            game: None,
            scores: Vec::new(),
            height,
            width
        }
    }

    fn update(&mut self, ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::UpdateScore((game, scores)) => {
                info!("Update Score");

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
                //TODO as thread?
                let draw = || -> Result<()> {
                    self.draw_bar()?;
                    self.draw_ratings()?;
                    self.draw_pie()?;
                    self.draw_chart()?;
                    Ok(())
                };

                if let Err(err) = draw() {
                    error!("Draw Error: {err}");
                }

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
                                    info!("No Game");
                                    // callback.emit(Msg::Refresh);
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
                                <div id="chart" style="background-color: white"></div>
                            </div>
                            <div class="content">
                                <div id="pie" style="background-color: white"></div>
                            </div>
                            <div class="content">
                                <div id="rating" style="background-color: white"></div>
                            </div>
                        </div>
                    }
                }
                None => {
                    html!{<div>{"No active Game..."}</div>}
                }
            
            }
        };

        add_background(chart, false)
    }

}

impl Statistics {

    fn draw_pie(&self) -> Result<()> {

        let pie_data = cal_pie(&self.game.clone().unwrap(), &self.scores);

        let chart = Chart::new()
        .title(
            Title::new()
            .text("Sum of Scores")
            .left("center")
            .text_style(
                TextStyle::new()
                .font_size(TITLE_SIZE)
                .font_weight(FONT_WEIGHT)
            )
            // .padding(Padding::Single(50.0))
        )
        .tooltip(Tooltip::new().trigger(Trigger::Item))
        .series(
            Pie::new()
            // .rose_type(PieRoseType::Radius)
            .data(pie_data.points)
            .label(
                Label::new()
                .show(true)
                .position(LabelPosition::Outside)
                .font_size(18)
                .font_weight(FONT_WEIGHT)
            )
        );

        let renderer = WasmRenderer::new(self.width, self.height);
        renderer.render("pie", &chart)?;   

        Ok(())
    }

    fn draw_bar(&self) -> Result<()> {

        let bar_data = cal_bar(&self.game.clone().unwrap(), &self.scores);

        let chart = Chart::new()
        .title(
            Title::new()
            .text("Leaderboard")
            .left("center")
            .text_style(
                TextStyle::new()
                .font_size(TITLE_SIZE)
                .font_weight(FONT_WEIGHT)
            )
        )
        .y_axis(
            Axis::new()
            .type_(AxisType::Category)
            .data(bar_data.players)
            .axis_label(AxisLabel::new().font_size(FONT_SIZE))
        )
        .x_axis(Axis::new().type_(AxisType::Value).show(false))
        .tooltip(Tooltip::new().trigger(Trigger::Axis))
        .series(
            Bar::new()
            .data(bar_data.points)
            .label(
                Label::new()
                .show(true)
                .position(LabelPosition::Inside)
                .font_size(FONT_SIZE)
                .font_weight(FONT_WEIGHT)
            )
        );

        let renderer = WasmRenderer::new(self.width, self.height);
        renderer.render("bar", &chart)?;

        Ok(())
    }

    fn draw_ratings(&self) -> Result<()> {

        let rating_data = cal_ratings(&self.game.clone().unwrap(), &self.scores);

        let chart = Chart::new()
        .title(
            Title::new()
            .text("Right / Wrong Ratio")
            .left("center")
            .text_style(
                TextStyle::new()
                .font_size(TITLE_SIZE)
                .font_weight(FONT_WEIGHT)
            )
        )
        .x_axis(
            Axis::new()
            .type_(AxisType::Category)
            .data(rating_data.player.iter().map(|p| p.name.clone()).collect())
            .axis_label(AxisLabel::new().font_size(FONT_SIZE))
        )
        .y_axis(Axis::new().type_(AxisType::Value).axis_label(AxisLabel::new().font_size(FONT_SIZE)))
        .tooltip(Tooltip::new().trigger(Trigger::Axis))
        .series(
            Bar::new()
            .data(rating_data.rating)
        );

        let renderer = WasmRenderer::new(self.width, self.height);
        renderer.render("rating", &chart)?;

        Ok(())

    }

    fn draw_chart(&self) -> Result<()> {

        let chart_data = cal_chart(&self.game.clone().unwrap(), &self.scores);

        // info!("{:#?}", &chart_data);

        let chart = Chart::new()
        .title(
            Title::new()
            .text("Score History")
            .left("center")
            .text_style(
                TextStyle::new()
                .font_size(TITLE_SIZE)
                .font_weight(FONT_WEIGHT)
            )
        )
        .x_axis(
            Axis::new()
            .type_(AxisType::Category)
            .data(chart_data.axis)
            .axis_label(AxisLabel::new().font_size(FONT_SIZE))
        )
        .y_axis(Axis::new().type_(AxisType::Value).axis_label(AxisLabel::new().font_size(FONT_SIZE)))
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

        let renderer = WasmRenderer::new(self.width, self.height);
        renderer.render("chart", &chart)?;

        Ok(())

    }


}

struct BarData {
    players: Vec<String>,
    points: Vec<DataPointItem>,
}

fn cal_bar(game: &SavedGame, scores: &[SavedScore]) -> BarData {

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

fn cal_pie(game: &SavedGame, scores: &[SavedScore]) -> PieData {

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
    player: Vec<SavedPlayer>,
    rating: Vec<DataPointItem>,
}

fn cal_ratings(game: &SavedGame, scores: &[SavedScore]) -> RatingData {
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

fn cal_chart(game: &SavedGame, db_scores: &[SavedScore]) -> ChartData {

    let names = game.players.iter().map(|player| {
        player.name.clone()
    }).collect::<Vec<_>>();

    let db_scores: &[SavedScore] = db_scores;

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