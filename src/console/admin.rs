use laravel::console::{Console, command};
use laravel::model::update;

use crate::models::User;

/// Promove um usuário existente a administrador.
#[command("user:admin")]
pub async fn make_admin(
    /// E-mail do usuário.
    email: String,
    console: &mut Console,
) -> laravel::Result<()> {
    let mut user = User::query()
        .filter(User::email.eq(email.trim().to_lowercase()))
        .first()
        .await?
        .ok_or_else(|| laravel::abort_with(404, "Usuário não encontrado."))?;

    update!(user { is_admin: true }).await?;

    console.success(format!("{} agora é administrador.", user.email));

    Ok(())
}
