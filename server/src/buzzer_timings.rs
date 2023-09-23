use std::sync::RwLock;
use axum::{Json, response::IntoResponse, http::StatusCode};
use nq_logic::timestamp::Timestamp;

static TIMESTAMPS: RwLock<Vec<Timestamp>> = RwLock::new(Vec::new());


pub async fn add_timestamp(Json(payload): Json<Timestamp>) ->  impl IntoResponse {
    println!("{payload:?}");

    let res = TIMESTAMPS.write();
    match res {
        Ok(mut vec) => {
            vec.push(payload);
            StatusCode::OK
        }
        Err(e) => {
            println!("{e:?}");
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
    
}

pub async fn filter_timestamp() -> impl IntoResponse {

    let res = TIMESTAMPS.write();
    match res {
        Ok(mut vec) => {
            let mut best_vec: Vec<Timestamp> = vec![];

            vec.sort();
            for ts in vec.iter() {
                match best_vec.iter().find(|best_ts| {ts.name.eq(&best_ts.name)}) {
                    Some(_) => (),
                    None => best_vec.push(ts.clone())
                }
            }
            vec.clear();
            vec.append(&mut best_vec);
            StatusCode::OK
            
        }
        Err(e) => {
            println!("{e:?}");
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

pub async fn del_timestamp(Json(timestamp): Json<Timestamp>) -> impl IntoResponse {
    let res = TIMESTAMPS.write();
    match res {
        Ok(mut vec) => {

            if let Some(index) = vec.iter().position(|ts| ts == &timestamp) {
                vec.remove(index);
            }
            StatusCode::OK
            
        }
        Err(e) => {
            println!("{e:?}");
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}
pub async fn clear_timestamp() -> impl IntoResponse {
    let res = TIMESTAMPS.write();
    match res {
        Ok(mut vec) => {
            vec.clear();
            StatusCode::OK
            
        }
        Err(e) => {
            println!("{e:?}");
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

pub async fn get_timestamps() -> impl IntoResponse {
    let res = TIMESTAMPS.read();
    match res {
        Ok(vec) => {
            
            Json(vec.clone())
            
        }
        Err(e) => {
            println!("{e:?}");
            Json(vec![])
        }
    }

}

