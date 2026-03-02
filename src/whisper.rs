use anyhow::Result;
use reqwest::multipart::{Form, Part};
use std::fs;
use std::path::Path;

pub async fn whisper_transcribe() -> Result<String> {
    let api_key = std::env::var("GROQ_API_KEY")?;

    // Correct path where your mic code saves the file
    let file_path = Path::new("/tmp/voice_input.wav");

    if !file_path.exists() {
        eprintln!("[WHISPER] ERROR: /tmp/voice_input.wav not found");
        return Ok("".into());
    }

    let audio_bytes = fs::read(file_path)?;
    println!("[WHISPER] Loaded WAV file, {} bytes", audio_bytes.len());

    let part = Part::bytes(audio_bytes)
        .file_name("voice_input.wav")
        .mime_str("audio/wav")?;

    let form = Form::new()
        .text("model", "whisper-large-v3-turbo")
        .part("file", part);

    let client = reqwest::Client::new();

    let resp = client
        .post("https://api.groq.com/openai/v1/audio/transcriptions")
        .header("Authorization", format!("Bearer {}", api_key))
        .multipart(form)
        .send()
        .await?;

    let raw = resp.text().await?;
    println!("[WHISPER RAW] {}", raw);

    let json: serde_json::Value = serde_json::from_str(&raw)?;
    Ok(json["text"].as_str().unwrap_or("").to_string())
}
