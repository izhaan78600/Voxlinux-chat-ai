use gtk4::prelude::*;
use gtk4::Application;

mod runtime;
mod ui;
mod groq;
mod voice;
mod whisper;
mod email_send;
mod email_read;

fn main() {
    println!("DEBUG ENV:");
    println!("GROQ = {:?}", std::env::var("GROQ_API_KEY"));
    println!("OPENAI = {:?}", std::env::var("OPENAI_API_KEY"));
    println!("EMAIL_USER = {:?}", std::env::var("EMAIL_USER"));
    println!("EMAIL_PASS = {:?}", std::env::var("EMAIL_PASS"));

    let app = Application::new(
        Some("com.voxlin.desktop"),
        Default::default(),
    );

    app.connect_activate(|app| {
        ui::build_ui(app);
    });

    app.run();
}
