use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};
use serde::Deserialize;
use std::env;

#[derive(Debug, Deserialize)]
struct GroqChoice {
    message: GroqMessage,
}

#[derive(Debug, Deserialize)]
struct GroqMessage {
    content: String,
}

#[derive(Debug, Deserialize)]
struct GroqResponse {
    choices: Vec<GroqChoice>,
}

pub async fn ask_groq(user_msg: &str) -> Result<String, String> {
    let api_key = std::env::var("GROQ_API_KEY")
        .map_err(|_| "Missing GROQ_API_KEY".to_string())?;

    let client = reqwest::Client::new();

    let body = serde_json::json!({
        "model": "llama-3.3-70b-versatile",
        "messages": [
            {
                "role": "system",
                "content": "You are Voxlin AI: short, funny, sarcastic, slightly savage, but helpful. Keep replies brief, playful, and witty. Roast lightly but never insult. Format cleanly."
            },
            {
                "role": "user",
                "content": user_msg
            }
        ],
        "max_tokens": 120,
        "temperature": 0.7
    });

    let res = client
        .post("https://api.groq.com/openai/v1/chat/completions")
        .bearer_auth(api_key)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Request error: {e}"))?;

    let raw = res.text().await.map_err(|e| e.to_string())?;

    #[derive(serde::Deserialize)]
    struct ChoiceMsg {
        message: Msg,
    }
    #[derive(serde::Deserialize)]
    struct Msg {
        content: String,
    }
    #[derive(serde::Deserialize)]
    struct GroqRes {
        choices: Vec<ChoiceMsg>,
    }

    let parsed: GroqRes =
        serde_json::from_str(&raw).map_err(|e| format!("Parsing error: {e}\nRaw: {raw}"))?;

    Ok(parsed.choices[0].message.content.clone())
}
