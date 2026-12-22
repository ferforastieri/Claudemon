use laravel::auth::{Authenticated, EmailVerification, InvalidVerificationLink, MustVerifyEmail};
use laravel::prelude::*;
use laravel::url::InvalidSignature;
use serde_json::{Value, json};

use crate::http::handlers::pages;
use crate::models::User;

#[laravel::auth::page(verification_notice)]
pub async fn notice(user: Authenticated<User>) -> Response {
    if user.has_verified_email() {
        return Redirect::to("/perfil").into_response();
    }

    pages::shell(
        "Verificação de e-mail",
        "Confirme seu e-mail para concluir a configuração da conta.",
    )
    .into_response()
}

pub async fn resend(user: Authenticated<User>, verification: EmailVerification<User>) -> laravel::Result<Json<Value>> {
    if user.has_verified_email() {
        return Ok(Json(json!({ "redirect": "/perfil" })));
    }

    verification.send_link(&user).await?;

    Ok(Json(json!({ "status": "Enviamos um novo link de verificação." })))
}

#[laravel::auth::page(verify_email)]
pub async fn verify(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    if let Err(error) = verification.verify().await {
        if error.is::<InvalidSignature>() || error.is::<InvalidVerificationLink>() {
            return Ok(Redirect::to("/verify-email").with(
                "status",
                "Esse link de verificação expirou ou é inválido. Peça um novo link.",
            ));
        }

        return Err(error);
    }

    Ok(Redirect::to("/perfil").with("status", "E-mail confirmado."))
}
