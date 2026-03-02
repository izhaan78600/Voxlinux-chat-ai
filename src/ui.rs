use gtk4::cairo::{self};
use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, DrawingArea, Entry, Button,
    Box as GtkBox, Orientation, ScrolledWindow, Label, Align,
};
use gtk4::{gdk, CssProvider, STYLE_PROVIDER_PRIORITY_APPLICATION};
use gtk4::cairo::Context;

use std::f64::consts::PI;

use crate::runtime::RT;
use crate::groq::ask_groq;
use crate::voice::record_audio::record_audio;
use crate::voice::tts;
use crate::whisper::whisper_transcribe;
use crate::email_send::send_email;
use crate::email_read::{fetch_folder, open_email};

use regex::Regex;

// =====================================================================
// Chat Bubble
// =====================================================================
pub fn push(chat: &GtkBox, text: &str, user: bool) {
    let row = GtkBox::new(Orientation::Horizontal, 6);
    row.set_halign(if user { Align::End } else { Align::Start });

    let lbl = Label::new(Some(text));
    lbl.set_wrap(true);

    lbl.add_css_class("bubble");
    lbl.add_css_class(if user { "bubble-user" } else { "bubble-ai" });
    lbl.add_css_class("fade-in");

    row.append(&lbl);
    chat.append(&row);

    if let Some(parent) = chat.parent() {
        if let Ok(scroll) = parent.downcast::<ScrolledWindow>() {
            let adj = scroll.vadjustment();
            adj.set_value(adj.upper() - adj.page_size());
        }
    }
}

// =====================================================================
// Email Send
// =====================================================================
fn extract_email_and_message(raw: &str) -> Option<(String, String)> {
    let lowered = raw.to_lowercase();

    // 1. Must contain the keyword "to"
    let after_to = lowered.split(" to ").nth(1)?;  

    // 2. Stop at "saying" or ":" or end
    let (email_part, msg_part) = if after_to.contains(" saying ") {
        let parts: Vec<&str> = after_to.splitn(2, " saying ").collect();
        (parts[0], parts[1])
    } else if after_to.contains(':') {
        let parts: Vec<&str> = after_to.splitn(2, ':').collect();
        (parts[0], parts[1])
    } else {
        (after_to, "")
    };

    // 3. Normalize spoken email words
    let mut email = email_part.to_string();
    email = email.replace(" at ", "@")
                 .replace(" dot ", ".")
                 .replace(" underscore ", "_")
                 .replace(" dash ", "-")
                 .replace(" ", "");

    // 4. Validate email with regex
    let email_re = Regex::new(r"[a-zA-Z0-9._%+-]+@[a-z0-9.-]+\.[a-z]{2,}").unwrap();
    let email_final = email_re.find(&email)?.as_str().to_string();

    let message = msg_part.trim().to_string();
    Some((email_final, message))
}

// =====================================================================
// NEW — Intelligent Voice Email Sender
// =====================================================================
fn handle_email_send(chat: &GtkBox, raw: &str) {
    let (to, user_msg) = match extract_email_and_message(raw) {
        Some(v) => v,
        None => {
            push(chat, "❌ Could not extract email & message from your speech.", false);
            return;
        }
    };

    let chat_clone = chat.clone();

    gtk4::glib::MainContext::default().spawn_local(async move {
        push(&chat_clone, &format!("📨 Preparing email to {}…", to), false);

        // Ask Groq to generate a proper email
        let prompt = format!(
            "Write a short friendly email.\nRecipient: {}\nContent: {}\nFormat:\nSUBJECT: <subject>\nBODY:\n<body>",
            to, user_msg
        );

        let formatted = RT.spawn(async move { ask_groq(&prompt).await }).await;

        let formatted = match formatted {
            Ok(Ok(v)) => v,
            _ => {
                push(&chat_clone, "❌ Could not generate email content.", false);
                return;
            }
        };

        // Parse AI output
        let subject = formatted
            .lines()
            .find(|l| l.starts_with("SUBJECT:"))
            .unwrap_or("SUBJECT: Message")
            .replacen("SUBJECT:", "", 1)
            .trim()
            .to_string();

        let body = formatted
            .split("BODY:")
            .nth(1)
            .unwrap_or("Hello!")
            .trim()
            .to_string();

        push(&chat_clone, &format!("📧 Sending to {}…", to), false);

        let send_res = RT.spawn(async move { send_email(&to, &subject, &body).await }).await;

        match send_res {
            Ok(Ok(())) => push(&chat_clone, "✅ Email Sent!", false),
            Ok(Err(e)) => push(&chat_clone, &format!("❌ Send Failed: {}", e), false),
            Err(_) => push(&chat_clone, "❌ Runtime error.", false),
        }
    });
}
// =====================================================================
// Email Folder Reader
// =====================================================================
fn handle_email_folder(chat: &GtkBox, folder_cmd: String) {
    let chat_clone = chat.clone();

    gtk4::glib::MainContext::default().spawn_local(async move {
        push(&chat_clone, "📨 Reading mailbox…", false);

        let result: String = fetch_folder(&folder_cmd)
            .await
            .unwrap_or_else(|e| format!("❌ IMAP Error: {}", e));

        push(&chat_clone, &result, false);
    });
}

// =====================================================================
// Build UI
// =====================================================================
pub fn build_ui(app: &Application) {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("Voxlin Assistant")
        .default_width(480)
        .default_height(650)
        .resizable(false)
        .build();

    // =====================================================================
    // CSS
    // =====================================================================
    let provider = CssProvider::new();
    provider.load_from_data(
        r#"
        window { background: #05080d; }

        .bubble {
            padding: 12px 16px;
            margin: 10px;
            border-radius: 14px;
            font-size: 15px;
            animation: fadeIn 0.35s ease-out;
        }

        .bubble-user {
            background: linear-gradient(135deg, #004f63, #009dff);
            color: #d9faff;
            border: 1px solid #00b3ff;
        }

        .bubble-ai {
            background: linear-gradient(135deg, #0d0d0d, #1a1d22);
            color: #d4f7ff;
            border: 1px solid #00e1ff33;
        }
        "#
    );

    gtk4::style_context_add_provider_for_display(
        &gdk::Display::default().unwrap(),
        &provider,
        STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    // =====================================================================
    // Layout
    // =====================================================================
    let root = GtkBox::new(Orientation::Vertical, 12);

    // =====================================================================
    // Animation
    // =====================================================================
    let drawing = DrawingArea::new();
    drawing.set_content_height(220);

    let mut t: f64 = 0.0;

    drawing.set_draw_func(move |_, cr: &Context, w, h| {
        t += 0.035_f64;

        let gradient = cairo::LinearGradient::new(0.0, 0.0, 0.0, h as f64);
        gradient.add_color_stop_rgba(0.0, 0.02, 0.03, 0.05, 1.0);
        gradient.add_color_stop_rgba(1.0, 0.01, 0.01, 0.015, 1.0);
        cr.set_source(&gradient);
        cr.rectangle(0.0, 0.0, w as f64, h as f64);
        cr.fill().ok();

        let cx = w as f64 / 2.0;
        let cy = h as f64 / 2.0;

        let base = 42.0 + (t * 1.3_f64).sin() * 4.5;

        let core = base * 0.65 + (t * 3.0_f64).cos() * 5.0;
        cr.arc(cx, cy, core, 0.0, PI * 2.0);
        cr.set_source_rgba(0.0, 0.95, 1.0, 1.0);
        cr.fill().ok();
    });

    drawing.add_tick_callback(|w, _| {
        w.queue_draw();
        gtk4::glib::ControlFlow::Continue
    });

    // =====================================================================
    // Chat UI
    // =====================================================================
    let chat_box = GtkBox::new(Orientation::Vertical, 10);
    let scroll = ScrolledWindow::new();
    scroll.set_vexpand(true);
    scroll.set_child(Some(&chat_box));

    let input_row = GtkBox::new(Orientation::Horizontal, 8);

    let input = Entry::new();
    input.set_placeholder_text(Some("Ask me anything…"));

    let mic = Button::with_label("🎤");
    let send = Button::with_label("Send");

    input_row.append(&input);
    input_row.append(&mic);
    input_row.append(&send);

    root.append(&drawing);
    root.append(&scroll);
    root.append(&input_row);

    window.set_child(Some(&root));
    window.present();

    // =====================================================================
    // SEND BUTTON LOGIC
    // =====================================================================
    {
        let chat = chat_box.clone();
        let input_box = input.clone();

        send.connect_clicked(move |_| {
            let msg = input_box.text().to_string();
            if msg.is_empty() {
                push(&chat, "⚠ Empty message", false);
                return;
            }

            let lower = msg.to_lowercase();

            // SEND EMAIL
            // Email intention detector (handles voice + text)
let is_email_cmd =
    lower.starts_with("send email")
    || lower.starts_with("send an email")
    || lower.starts_with("send a mail")
    || lower.starts_with("email to")
    || lower.starts_with("mail to")
    || (lower.contains("@") && lower.contains("send"))
    || lower.contains("saying")      // voice: "send email saying hello"
    || lower.contains("at gmail")    // voice: "lifecart at gmail dot com"
    || lower.contains("at yahoo")
    || lower.contains("at outlook");

if is_email_cmd {
    input_box.set_text("");
    handle_email_send(&chat, &msg);
    return;
}
            // OPEN EMAIL
            if lower.starts_with("open email") {
                if let Some(num_str) = lower.split_whitespace().nth(2) {
                    if let Ok(num) = num_str.parse::<usize>() {
                        let chat_clone = chat.clone();
                        gtk4::glib::MainContext::default().spawn_local(async move {
                            push(&chat_clone, "📖 Opening email…", false);

                            let result =
                                open_email(num).await.unwrap_or("❌ Failed to open email".into());

                            push(&chat_clone, &result, false);
                        });
                    }
                }
                input_box.set_text("");
                return;
            }

            // READ FOLDER
            if lower.starts_with("read ") {
                let folder = msg.clone();
                input_box.set_text("");
                handle_email_folder(&chat, folder);
                return;
            }

            // NORMAL CHAT
            push(&chat, &msg, true);
            input_box.set_text("");

            let chat_clone = chat.clone();
            gtk4::glib::MainContext::default().spawn_local(async move {
                let result = RT.spawn(async move { ask_groq(&msg).await }).await;

                let reply = match result {
                    Ok(Ok(t)) => t,
                    Ok(Err(e)) => format!("Groq Error: {}", e),
                    Err(e) => format!("Runtime Error: {}", e),
                };

                push(&chat_clone, &reply, false);

                let wav_path = "/tmp/voxlin_tts.wav";
                if tts::speak_piper(&reply, wav_path).is_ok() {
                    tts::play_audio(wav_path);
                }
            });
        });
    }

    // =====================================================================
    // MIC BUTTON LOGIC (VOICE EMAIL + CHAT)
    // =====================================================================
    {
        let chat = chat_box.clone();

        mic.connect_clicked(move |_| {
            let chat_outer = chat.clone();
            push(&chat_outer, "🎙 Listening…", true);

            gtk4::glib::MainContext::default().spawn_local(async move {

                // 1️⃣ RECORD AUDIO
                let _ = RT.spawn_blocking(|| record_audio()).await.unwrap();

                // 2️⃣ WHISPER TRANSCRIPTION
                let text = RT
                    .spawn(async move { whisper_transcribe().await.unwrap_or_default() })
                    .await
                    .unwrap_or_default();

                push(&chat_outer, &format!("🗣 {}", text), true);

                let lower = text.to_lowercase();

                // =====================================================
                // VOICE EMAIL SEND
                // =====================================================
                let is_voice_email =
    lower.starts_with("send email")
    || lower.starts_with("send an email")
    || lower.contains("send mail")
    || lower.contains("email to")
    || lower.contains("mail to")
    || (lower.contains("@") && lower.contains("send"))
    || lower.contains("saying")
    || lower.contains("at gmail")
    || lower.contains("at yahoo")
    || lower.contains("at outlook");

if is_voice_email {
    handle_email_send(&chat_outer, &text);
    return;
}
                {
                    handle_email_send(&chat_outer, &text);
                    return;
                }

                // =====================================================
                // READ INBOX
                // =====================================================
                if lower.contains("read inbox") {
                    handle_email_folder(&chat_outer, "INBOX".to_string());
                    return;
                }

                // =====================================================
                // READ SENT
                // =====================================================
                if lower.contains("read sent") {
                    handle_email_folder(&chat_outer, "[Gmail]/Sent Mail".to_string());
                    return;
                }

                // =====================================================
                // GENERIC READ FOLDER
                // =====================================================
                if lower.starts_with("read ") {
                    handle_email_folder(&chat_outer, text.clone());
                    return;
                }

                // =====================================================
                // OPEN EMAIL NUMBER
                // =====================================================
                if lower.starts_with("open email") {
                    if let Some(num_str) = lower.split_whitespace().nth(2) {
                        if let Ok(num) = num_str.parse::<usize>() {
                            let ui_clone = chat_outer.clone();
                            gtk4::glib::MainContext::default().spawn_local(async move {
                                push(&ui_clone, "📖 Opening email…", false);

                                let result = open_email(num)
                                    .await
                                    .unwrap_or("❌ Unable to open email".into());

                                push(&ui_clone, &result, false);
                            });
                            return;
                        }
                    }
                }

                // =====================================================
                // NORMAL CHAT MODE
                // =====================================================
                let reply = RT
                    .spawn(async move { ask_groq(&text).await.unwrap_or_default() })
                    .await
                    .unwrap_or_default();

                push(&chat_outer, &reply, false);

                // TTS
                let reply_copy = reply.clone();
                RT.spawn_blocking(move || {
                    let wav = "/tmp/voxlin_tts.wav";
                    if tts::speak_piper(&reply_copy, wav).is_ok() {
                        tts::play_audio(wav);
                    }
                });
            });
        });
    }
}
