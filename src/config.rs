use std::time::Duration;

pub struct AiConfig {
    pub account_id: Option<String>,
    pub api_token: Option<String>,
    pub gateway_id: Option<String>,
    pub model: String,
    pub embedding_model: String,
    pub timeout: Duration,
}

impl AiConfig {
    pub fn from_env() -> Self {
        let timeout_secs = std::env::var("AI_CHAT_TIMEOUT")
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .unwrap_or(30);
        Self {
            account_id: std::env::var("CLOUDFLARE_ACCOUNT_ID")
                .ok()
                .filter(|value| !value.is_empty()),
            api_token: std::env::var("CLOUDFLARE_API_TOKEN")
                .ok()
                .filter(|value| !value.is_empty()),
            gateway_id: std::env::var("CLOUDFLARE_AI_GATEWAY_ID")
                .ok()
                .filter(|value| !value.is_empty()),
            model: std::env::var("CLOUDFLARE_AI_MODEL")
                .ok()
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| "@cf/meta/llama-3.3-70b-instruct-fp8-fast".to_string()),
            embedding_model: std::env::var("CLOUDFLARE_AI_EMBEDDING_MODEL")
                .ok()
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| "@cf/baai/bge-base-en-v1.5".to_string()),
            timeout: Duration::from_secs(timeout_secs.max(1)),
        }
    }

    pub fn account(&self) -> &str {
        self.account_id.as_deref().unwrap_or("test")
    }
}

pub fn app_url() -> String {
    std::env::var("APP_URL")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "http://localhost:8080".to_string())
        .trim_end_matches('/')
        .to_string()
}

pub fn app_key() -> String {
    std::env::var("APP_KEY")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "claudemon-local-key".to_string())
}

pub fn bcrypt_rounds() -> u32 {
    std::env::var("BCRYPT_ROUNDS")
        .ok()
        .and_then(|value| value.parse::<u32>().ok())
        .filter(|rounds| (4..=31).contains(rounds))
        .unwrap_or(12)
}

pub fn http_client(timeout: Duration) -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(timeout)
        .build()
        .unwrap_or_else(|_| reqwest::Client::new())
}

pub fn ai_api_base() -> String {
    std::env::var("CLAUDEMON_AI_API_BASE")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "https://api.cloudflare.com/client/v4".to_string())
        .trim_end_matches('/')
        .to_string()
}

pub fn ai_gateway_base() -> String {
    std::env::var("CLAUDEMON_AI_GATEWAY_BASE")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "https://gateway.ai.cloudflare.com/v1".to_string())
        .trim_end_matches('/')
        .to_string()
}
