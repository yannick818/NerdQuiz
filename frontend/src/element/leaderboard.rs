use crate::prelude::*;

use nq_logic::db_items::*;

use std::{collections::HashMap, cmp::Ordering};

use yew::prelude::*;

//TODO trophy

pub fn create_leaderboard(game: &ActiveGame, scores: &Vec<ActiveScore>) -> Html {

    let mut summery: HashMap<String, i32> = game.players.iter()
    .map(|p| (p.name.clone(), 0))
    .collect::<HashMap<String, i32>>();

    for score in scores {
        match summery.get_mut(&score.player.name) {
            Some(sum) => {
                *sum += score.points;
            }
            None => error!("Player {} not found", &score.player.name),
        }
    }

    let mut places: Vec<(String, i32)> = summery.into_iter().collect();
    places.sort_by(|a, b| {
        let cmp = a.1.cmp(&b.1).reverse();
        if cmp == Ordering::Equal {
            a.0.cmp(&b.0)
        } else {
            cmp
        }
    });

    //(place, sum)
    let mut last = (usize::MIN, i32::MAX);
    
    html!{
        <>
            <h1 class="title is-1">{&game.name}</h1>
                <table class="table">
                    <thead>
                        <tr>
                            <th>{"Place"}</th>
                            <th>{"Player"}</th>
                            <th>{"Score"}</th>
                        </tr>
                    </thead>
                    <tbody>
                        {
                            places.iter().enumerate().map(|(i, (name, sum))| {
                                let place = if *sum < last.1 {
                                    i+1
                                } else {
                                    last.0
                                };
                                last = (place, *sum);
                                // log(&format!("Place:{} Sum:{}", last.0, last.1));
                                html!{
                                    <tr>
                                        <td>{place}</td>
                                        <td>{name}</td>
                                        <td>{sum}</td>
                                    </tr>
                                }
                            }).collect::<Html>()
                        }
                    </tbody>
                </table>
            </>
    }
}
