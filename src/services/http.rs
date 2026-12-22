use std::time::Duration;

use serde::de::DeserializeOwned;

use crate::error::AppError;

#[derive(Debug, Clone)]
pub enum HttpFailure {
    Status(u16),
    Network,
}

pub async fn get_text(url: &str, user_agent: Option<&str>) -> Result<String, HttpFailure> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|_| HttpFailure::Network)?;
    let mut last = HttpFailure::Network;
    for _ in 0..3 {
        let mut request = client.get(url);
        if let Some(agent) = user_agent {
            request = request.header("user-agent", agent);
        }
        match request.send().await {
            Ok(response) => {
                let status = response.status().as_u16();
                if (200..300).contains(&status) {
                    return response.text().await.map_err(|_| HttpFailure::Network);
                }
                last = HttpFailure::Status(status);
                if (400..500).contains(&status) {
                    return Err(last);
                }
            }
            Err(_) => last = HttpFailure::Network,
        }
    }
    Err(last)
}

pub async fn get_json<T: DeserializeOwned>(url: &str) -> Result<T, HttpFailure> {
    let text = get_text(url, None).await?;
    serde_json::from_str(&text).map_err(|_| HttpFailure::Network)
}

impl From<HttpFailure> for AppError {
    fn from(failure: HttpFailure) -> Self {
        match failure {
            HttpFailure::Status(status) => AppError::new(502, format!("O serviço externo retornou o status {status}.")),
            HttpFailure::Network => AppError::new(504, "O serviço externo demorou demais ou ficou indisponível."),
        }
    }
}
