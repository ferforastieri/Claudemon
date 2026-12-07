use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::profile;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required.message("Informe seu e-mail."), email.message("Informe um e-mail válido."))]
    email: String,
    #[validate(required.message("Informe sua senha."))]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required.message("Informe seu nome."), max_length(255).message("O nome pode ter no máximo 255 caracteres."))]
    name: String,
    #[transform(lowercase)]
    #[validate(required.message("Informe seu e-mail."), email.message("Informe um e-mail válido."), unique(User::email).message("Este e-mail já está em uso."))]
    email: String,
    #[validate(required.message("Informe uma senha."), password.message("A senha precisa ter pelo menos 8 caracteres."), confirmed.message("As senhas não coincidem."))]
    password: Password,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("Auth/Login", props! {})
}

pub async fn login(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Redirect> {
    let Some(user) = auth.validate(&form.email, &form.password).await? else {
        laravel::validation::invalid!(email => "E-mail ou senha incorretos.");
    };

    auth.login(&user).remember(form.remember).await?;

    Ok(Redirect::intended(profile::show, ()))
}

pub async fn show_register() -> Page {
    inertia::render("Auth/Register", props! {})
}

pub async fn register(
    auth: Auth<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<Register>,
) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    auth.login(&user).await?;
    verification.send_link(&user).await?;

    Ok(Redirect::intended(profile::show, ())
        .with("status", "Conta criada. Enviamos um link para confirmar seu e-mail."))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/"))
}
