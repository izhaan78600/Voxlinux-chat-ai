use reqwest::Client;
use serde_json::json;
use dotenv::dotenv;
use std::env;

#[tokio::main]
async fn main() {
    dotenv().ok();

    let api = match env::var("GROQ_API_KEY") {
        Ok(v) => v,
        Err(_) => {
            println!("❌ GROQ_API_KEY missing in .env");
            return;
        }
    };

    let client = Client::new();

    let body = json!({
        "model": "llama-3.1-8b-instant",
        "messages": [
            {"role": "user", "content": "Hi"}
        ]
    });

    println!("➡ Sending request...");
    let resp = client
        .post("https://api.groq.com/openai/v1/chat/completions")
        .bearer_auth(api)
        .json(&body)
        .send()
        .await;

    match resp {
        Ok(r) => {
            let txt = r.text().await.unwrap_or("<<no text>>".into());
            println!("✅ Groq Response:\n{txt}");
        }
        Err(e) => {
            println!("❌ Error sending request: {e}");
        }
    }
}
