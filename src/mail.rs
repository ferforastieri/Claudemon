use serde_json::json;

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub async fn send_email(to: &str, subject: &str, html: &str) -> Result<(), String> {
    let from_address = std::env::var("MAIL_FROM_ADDRESS").unwrap_or_else(|_| "hello@example.com".to_string());
    let from_name = std::env::var("MAIL_FROM_NAME").unwrap_or_else(|_| "Claudemon".to_string());
    let from = format!("{from_name} <{from_address}>");
    let api_key = std::env::var("RESEND_API_KEY")
        .ok()
        .filter(|value| !value.trim().is_empty());
    let mailer = std::env::var("MAIL_MAILER")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "log".to_string());

    if mailer.eq_ignore_ascii_case("log") || api_key.is_none() {
        tracing::info!(
            to = %to,
            subject = %subject,
            html = %html,
            "mail (log transport)"
        );
        return Ok(());
    }

    let client = reqwest::Client::new();
    let response = client
        .post("https://api.resend.com/emails")
        .bearer_auth(api_key.unwrap_or_default())
        .json(&json!({
            "from": from,
            "to": [to],
            "subject": subject,
            "html": html,
        }))
        .send()
        .await
        .map_err(|error| format!("Falha ao enviar e-mail: {error}"))?;
    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        return Err(format!("Provedor de e-mail retornou {status}: {body}"));
    }
    Ok(())
}

pub async fn send_verification_email(to: &str, url: &str) -> Result<(), String> {
    let html = format!(
        "<p>Confirme seu e-mail no Claudemon:</p><p><a href=\"{}\">Confirmar e-mail</a></p><p>O link vale por 60 minutos.</p>",
        escape_html(url)
    );
    send_email(to, "Confirme seu e-mail", &html).await
}

pub async fn send_reset_email(to: &str, url: &str) -> Result<(), String> {
    let html = format!(
        "<p>Redefina sua senha no Claudemon:</p><p><a href=\"{}\">Redefinir senha</a></p><p>O link vale por 60 minutos.</p>",
        escape_html(url)
    );
    send_email(to, "Redefinir senha", &html).await
}
