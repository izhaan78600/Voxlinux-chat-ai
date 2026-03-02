use anyhow::Result;
use lettre::{
    Message, Transport,
    transport::smtp::authentication::Credentials,
    transport::smtp::SmtpTransport,
};

pub async fn send_email(to: &str, subject: &str, body: &str) -> Result<()> {
    let user = std::env::var("EMAIL_USER")?;
    let pass = std::env::var("EMAIL_PASS")?;

    let email = Message::builder()
        .from(user.parse()?)
        .to(to.parse()?)
        .subject(subject)
        .body(body.to_string())?;

    let creds = Credentials::new(user.clone(), pass);

    // ✔ Gmail correct configuration (STARTTLS)
    let mailer = SmtpTransport::starttls_relay("smtp.gmail.com")?
        .credentials(creds)
        .build();

    mailer.send(&email)
        .map_err(|e| anyhow::anyhow!("SMTP Send Error: {:?}", e))?;

    Ok(())
}
