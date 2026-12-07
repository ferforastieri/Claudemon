use laravel::auth::{Auth, Authenticated, EmailVerification};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required.message("Informe seu nome."), max_length(255).message("O nome pode ter no máximo 255 caracteres."))]
    name: String,
    #[transform(lowercase)]
    #[validate(required.message("Informe seu e-mail."), email.message("Informe um e-mail válido."), unique(User::email, ignore = user).message("Este e-mail já está em uso."))]
    email: String,
    #[validate(required.message("Confirme sua senha atual."), current_password.message("A senha atual está incorreta."))]
    profile_current_password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required.message("Confirme sua senha atual."), current_password.message("A senha atual está incorreta."))]
    current_password: Password,
    #[validate(required.message("Informe uma nova senha."), password.message("A senha precisa ter pelo menos 8 caracteres."), confirmed.message("As senhas não coincidem."))]
    password: Password,
}

pub async fn show(user: Authenticated<User>) -> Page {
    inertia::render("Account/Profile", props! { user => &*user })
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    if user.email != form.email {
        update!(user {
            name: &form.name,
            email: &form.email,
            email_verified_at: None,
        })
        .await?;

        verification.send_link(&user).await?;

        return Ok(Redirect::back().with(
            "status",
            "Perfil atualizado. Enviamos um link para confirmar o novo e-mail.",
        ));
    }

    update!(user { name: &form.name }).await?;

    Ok(Redirect::back().with("status", "Perfil atualizado."))
}

pub async fn update_password(auth: Auth<User>, Valid(form): Valid<UpdatePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    Ok(Redirect::back().with("status", "Senha atualizada."))
}
