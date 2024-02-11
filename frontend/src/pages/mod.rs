pub mod admin_view;
pub mod buzzer;
pub mod buzzer_queue;
pub mod game_setup;
pub mod guest_view;
pub mod home;
pub mod note_view;
pub mod player_bar;
pub mod player_form;
pub mod statistics;
pub mod user_note;

pub fn set_title(title: &str) {
    if let Some(doc) = web_sys::window().and_then(|win| win.document()) {
        doc.set_title(title)
    }
}
