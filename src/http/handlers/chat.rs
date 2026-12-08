use laravel::prelude::*;

use crate::models::User;
use crate::services::ai_chat;

#[laravel::input]
#[validate(authenticated)]
pub struct SendMessage {
    #[validate(required.message("Escreva uma mensagem."), max_length(2000).message("A mensagem pode ter no máximo 2000 caracteres."))]
    message: String,
    #[serde(default)]
    direction: String,
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<SendMessage>) -> laravel::Result<Redirect> {
    let target = match form.direction.as_str() {
        "a" | "b" | "c" | "b2" => format!("/?direction={}", form.direction),
        _ => "/".to_string(),
    };

    match ai_chat::send(user.id, form.message.trim()).await {
        Ok(()) => Ok(Redirect::to(&target)),
        Err(error) => {
            tracing::warn!(error = %error, "chat provider failed");

            Ok(Redirect::to(&target).with(
                "chat_error",
                "Não foi possível obter resposta do assistente agora. Tente novamente.",
            ))
        }
    }
}
