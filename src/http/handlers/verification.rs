use laravel::auth::{Authenticated, EmailVerification, InvalidVerificationLink, MustVerifyEmail};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::url::InvalidSignature;

use crate::http::handlers::profile;
use crate::models::User;

#[laravel::auth::page(verification_notice)]
pub async fn notice(user: Authenticated<User>) -> Response {
    if user.has_verified_email() {
        return Redirect::intended(profile::show, ()).into_response();
    }

    inertia::render("Auth/VerifyEmail", props! { email => &user.email }).into_response()
}

pub async fn resend(user: Authenticated<User>, verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    if user.has_verified_email() {
        return Ok(Redirect::intended(profile::show, ()));
    }

    verification.send_link(&user).await?;

    Ok(Redirect::back().with("status", "Enviamos um novo link de verificação."))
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

    Ok(Redirect::intended(profile::show, ()).with("status", "E-mail confirmado."))
}
