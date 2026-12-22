use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::http::Download;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{NewsReview, User};

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteAccount {
    #[validate(required.message("Confirme sua senha."), current_password.message("A senha está incorreta."))]
    password: Password,
    #[validate(required.message("Digite EXCLUIR para confirmar."))]
    confirmation: String,
}

pub async fn export(user: Authenticated<User>) -> laravel::Result<Download> {
    let reviews = NewsReview::query()
        .filter(NewsReview::reviewer_id.eq(user.id))
        .get()
        .await?;
    let data = json!({
        "exported_at": laravel::now(),
        "account": &*user,
        "news_reviews": reviews,
    });
    let contents = serde_json::to_string_pretty(&data)
        .map_err(|error| laravel::abort_with(500, format!("Falha ao gerar a exportação: {error}")))?;

    Ok(Download::new("dados-claudemon.json", contents))
}

pub async fn destroy(
    auth: Auth<User>,
    user: Authenticated<User>,
    Valid(form): Valid<DeleteAccount>,
) -> laravel::Result<Json<Value>> {
    if form.confirmation.trim() != "EXCLUIR" {
        laravel::validation::invalid!(
            confirmation => "Digite EXCLUIR, em maiúsculas, para confirmar a exclusão."
        );
    }

    let user = (*user).clone();
    user.delete().await?;
    auth.logout().await?;

    Ok(Json(json!({
        "status": "Sua conta e seus dados foram excluídos.",
        "redirect": "/",
    })))
}
