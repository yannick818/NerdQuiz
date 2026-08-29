use wasm_bindgen::{closure::Closure, JsValue};

pub mod admin_view;
pub mod buzzer;
pub mod buzzer_queue;
pub mod game_setup;
pub mod guest_view;
pub mod home;
pub mod note_view;
pub mod inkognito_view;
pub mod player_bar;
pub mod player_form;
pub mod statistics;
pub mod user_note;
pub mod user_inkognito;

use crate::prelude::*;

pub fn set_title(title: &str) {
    if let Some(doc) = web_sys::window().and_then(|win| win.document()) {
        doc.set_title(title)
    }
}

pub fn play_audio(sound: &str) {
    let audio = web_sys::HtmlAudioElement::new_with_src(sound).unwrap();
    let res = audio.play();
    match res {
        Ok(promise) => {
            let on_fulfill = Closure::wrap(Box::new(move |result| {
                // Log the result of the promise
                info!("Audio OK: {result:?}");
            }) as Box<dyn FnMut(JsValue)>);
        
            let _ = promise.then(&on_fulfill);
            on_fulfill.forget();

        },
        Err(err) => error!("Audio Error: {err:?}"),
    }
}