use laravel::auth::Auth;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::User;
use crate::services::ai_chat;

pub async fn index(auth: Auth<User>) -> laravel::Result<Json<Value>> {
    let (chat, authenticated) = match auth.user().await? {
        Some(user) => (ai_chat::load(user.id).await?, true),
        None => (None, false),
    };

    Ok(Json(json!({
        "chat": chat,
        "authenticated": authenticated,
    })))
}
