use std::process::{Command, Stdio};
use std::io::Write;
use std::fs::File;

use rodio::{OutputStream, Sink, Decoder};
use std::io::BufReader;

pub fn speak_piper(text: &str, output_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut child = Command::new("./piper/piper")
        .args([
            "--model",
            "./piper/voices/en_US-bryce-medium.onnx",
            "--output_file",
            output_path,
        ])
        .stdin(Stdio::piped())
        .spawn()?;

    {
        let stdin = child.stdin.as_mut().unwrap();
        stdin.write_all(text.as_bytes())?;
    }

    child.wait()?;
    Ok(())
}

pub fn play_audio(path: &str) {
    if let Ok((_stream, handle)) = OutputStream::try_default() {
        if let Ok(file) = File::open(path) {
            if let Ok(source) = Decoder::new(BufReader::new(file)) {
                let sink = Sink::try_new(&handle).unwrap();
                sink.append(source);
                sink.sleep_until_end();
            }
        }
    }
}
