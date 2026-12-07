use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct ChatConversation {
    pub id: i64,
    pub user_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct ChatMessage {
    pub id: i64,
    pub conversation_id: i64,
    pub role: String,
    pub content: String,
    pub model: Option<String>,
    pub prompt_tokens: Option<i32>,
    pub completion_tokens: Option<i32>,
    pub total_tokens: Option<i32>,
    pub citations: Option<serde_json::Value>,
    pub tools_used: Option<serde_json::Value>,
    pub created_at: Timestamp,
}
