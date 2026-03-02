use std::process::Command;
use std::error::Error;

pub fn record_audio() -> Result<(), Box<dyn Error + Send + Sync>> {
    // MUST MATCH whisper.rs
    let output = "record.wav";

    let status = Command::new("arecord")
    .args([
        "-f", "cd",
        "-d", "7",
        "-t", "wav",
        "/tmp/voice_input.wav",
    ])
        .status()?;

    if !status.success() {
        return Err("arecord failed".into());
    }

    Ok(())
}
