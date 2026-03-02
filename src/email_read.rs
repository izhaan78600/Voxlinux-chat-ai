use anyhow::Result;
use imap::Session;
use mailparse::{parse_mail, ParsedMail};
use native_tls::TlsConnector;
use std::net::TcpStream;

/// Connect to Gmail IMAP
fn connect() -> Result<Session<native_tls::TlsStream<TcpStream>>> {
    let user = std::env::var("EMAIL_USER")?;
    let pass = std::env::var("EMAIL_PASS")?;

    let tls = TlsConnector::builder().build()?;
    let client = imap::connect(("imap.gmail.com", 993), "imap.gmail.com", &tls)?;
    let session = client.login(user, pass).map_err(|e| e.0)?;

    Ok(session)
}

/// Extract a header value safely (for your mailparse version)
fn get_header(headers: &[mailparse::MailHeader], name: &str) -> String {
    for h in headers {
        if h.get_key_ref().eq_ignore_ascii_case(name) {
            return h.get_value().replace("\r", "").trim().to_string();
        }
    }
    "Unknown".into()
}

/// Extract readable body
fn extract_body(mail: &ParsedMail) -> String {
    if !mail.subparts.is_empty() {
        for p in &mail.subparts {
            let b = extract_body(p);
            if !b.trim().is_empty() {
                return b;
            }
        }
    }

    mail.get_body()
        .unwrap_or_default()
        .replace("\r", "")
        .trim()
        .to_string()
}

/// Pretty email formatter
fn format_email(mail: ParsedMail, index: usize) -> String {
    let from = get_header(&mail.headers, "From");
    let subject = get_header(&mail.headers, "Subject");
    let date = get_header(&mail.headers, "Date");
    let body = extract_body(&mail);

    format!(
        "📨 **Email {index}**\n\
         👤 From: {from}\n\
         📝 Subject: {subject}\n\
         🗓 Date: {date}\n\n\
         📩 Message:\n{body}\n"
    )
}

/// Read folder (INBOX, Spam, Sent)
pub async fn fetch_folder(cmd: &str) -> Result<String> {
    let mut session = connect()?;

    let folder = match cmd.to_lowercase().as_str() {
        c if c.contains("inbox") => "INBOX",
        c if c.contains("spam") => "[Gmail]/Spam",
        c if c.contains("sent") => "[Gmail]/Sent Mail",
        _ => "INBOX",
    };

    session.select(folder)?;

    let ids = session.search("ALL")?;
    if ids.is_empty() {
        return Ok("📭 No emails found.".into());
    }

    let mut list: Vec<u32> = ids.iter().copied().collect();
    list.sort();
    list.reverse();

    let mut out = String::new();

    for (i, uid) in list.into_iter().take(5).enumerate() {
        if let Ok(fetch) = session.fetch(format!("{uid}"), "RFC822") {
            let raw = fetch[0].body().unwrap_or(b"");
            if let Ok(mail) = parse_mail(raw) {
                out.push_str(&format_email(mail, i + 1));
                out.push_str("\n────────────────────────\n");
            }
        }
    }

    Ok(out)
}

/// Open single email
pub async fn open_email(index: usize) -> Result<String> {
    let mut session = connect()?;
    session.select("INBOX")?;

    let ids = session.search("ALL")?;
    if ids.is_empty() {
        return Ok("📭 Inbox empty".into());
    }

    let mut list: Vec<u32> = ids.iter().copied().collect();
    list.sort();
    list.reverse();

    if index == 0 || index > list.len() {
        return Ok("❌ Invalid email number".into());
    }

    let uid = list[index - 1];
    let fetch = session.fetch(format!("{uid}"), "RFC822")?;
    let raw = fetch[0].body().unwrap_or(b"");
    let mail = parse_mail(raw)?;

    Ok(format_email(mail, index))
}
