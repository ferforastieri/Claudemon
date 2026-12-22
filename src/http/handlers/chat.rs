use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::User;
use crate::services::ai_chat;

#[laravel::input]
#[validate(authenticated)]
pub struct SendMessage {
    #[validate(required.message("Escreva uma mensagem."), max_length(2000).message("A mensagem pode ter no máximo 2000 caracteres."))]
    message: String,
}

pub async fn show(user: Authenticated<User>) -> laravel::Result<Json<Value>> {
    let chat = ai_chat::load(user.id).await?;

    Ok(Json(json!({ "chat": chat })))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<SendMessage>) -> laravel::Result<Json<Value>> {
    match ai_chat::send(user.id, form.message.trim()).await {
        Ok(()) => {
            let chat = ai_chat::load(user.id).await?;

            Ok(Json(json!({ "chat": chat })))
        }
        Err(error) => {
            tracing::warn!(error = %error, "chat provider failed");

            Err(laravel::abort_with(
                502,
                "Não foi possível obter resposta do assistente agora. Tente novamente.",
            ))
        }
    }
}
