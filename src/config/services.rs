use laravel::config::Section;
use laravel::time::ExactDuration;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Ai {
    #[env("CLOUDFLARE_ACCOUNT_ID")]
    pub account_id: Option<String>,
    #[env("CLOUDFLARE_API_TOKEN")]
    pub api_token: Option<String>,
    #[env("CLOUDFLARE_AI_GATEWAY_ID")]
    pub gateway_id: Option<String>,
    #[env("CLOUDFLARE_AI_MODEL", default = "@cf/qwen/qwen3-30b-a3b-fp8")]
    pub model: String,
    #[env("CLOUDFLARE_AI_EMBEDDING_MODEL", default = "@cf/baai/bge-base-en-v1.5")]
    pub embedding_model: String,
    #[env("AI_CHAT_TIMEOUT", seconds, default = 30)]
    pub timeout: ExactDuration,
}
