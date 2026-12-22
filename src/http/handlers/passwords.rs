use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required.message("Informe seu e-mail."), email.message("Informe um e-mail válido."))]
    email: String,
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required.message("O link de redefinição é inválido."))]
    token: String,
    #[transform(lowercase)]
    #[validate(required.message("Informe seu e-mail."), email.message("Informe um e-mail válido."))]
    email: String,
    #[validate(required.message("Informe uma nova senha."), password.message("A senha precisa ter pelo menos 8 caracteres."), confirmed.message("As senhas não coincidem."))]
    password: Password,
}

pub async fn send_reset_link(
    passwords: Passwords<User>,
    Valid(form): Valid<ForgotPassword>,
) -> laravel::Result<Json<Value>> {
    passwords.send_reset_link(&form.email).await?;

    Ok(Json(json!({
        "status": "Se esse e-mail tiver uma conta, enviamos um link para redefinir a senha.",
    })))
}

pub async fn show_reset_password(
    passwords: Passwords<User>,
    Params(token): Params<String>,
    Query(ResetLink { email }): Query<ResetLink>,
) -> laravel::Result<Json<Value>> {
    let valid = passwords.validate(&email, &token).await?.is_some();

    Ok(Json(json!({
        "token": token,
        "email": email,
        "valid": valid,
    })))
}

pub async fn reset_password(
    passwords: Passwords<User>,
    Valid(form): Valid<ResetPassword>,
) -> laravel::Result<Json<Value>> {
    passwords.reset(&form.email, &form.token, &form.password).await?;

    Ok(Json(json!({
        "status": "Senha redefinida. Faça login com a nova senha.",
        "redirect": "/login",
    })))
}
