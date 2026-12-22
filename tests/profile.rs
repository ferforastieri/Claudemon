use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_profile_requires_authentication(app: Application) {
    app.get("/perfil").await.assert_redirect_to("/login").assert_guest();
}

#[laravel::test]
async fn the_profile_shows_the_authenticated_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/api/profile")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("user.name", user.name.as_str())
        .assert_json_path("user.email", user.email.as_str());

    Ok(())
}

#[laravel::test]
async fn users_can_update_their_name_and_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/api/profile")
        .from("/perfil")
        .acting_as(&user)
        .form([
            ("name", "Novo Nome"),
            ("email", "novo@example.com"),
            ("profile_current_password", "password"),
        ])
        .await
        .assert_ok();

    let updated = User::find(user.id).await?.expect("user should exist");
    assert_eq!(updated.name, "Novo Nome");
    assert_eq!(updated.email, "novo@example.com");
    assert!(updated.email_verified_at.is_none());
    mail.assert_queued_where::<VerificationEmail>(|queued| queued.has_to("novo@example.com"));

    Ok(())
}

#[laravel::test]
async fn changing_only_the_name_keeps_the_email_verified(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/profile")
        .from("/perfil")
        .acting_as(&user)
        .form([
            ("name", "Nome Atualizado"),
            ("email", user.email.as_str()),
            ("profile_current_password", "password"),
        ])
        .await
        .assert_ok();

    let updated = User::find(user.id).await?.expect("user should exist");
    assert_eq!(updated.name, "Nome Atualizado");
    assert!(updated.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn profile_changes_require_the_current_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/profile")
        .from("/perfil")
        .acting_as(&user)
        .json(serde_json::json!({
            "name": "Novo Nome",
            "email": "novo@example.com",
            "profile_current_password": "wrong-password"
        }))
        .await
        .assert_status(422)
        .assert_invalid_messages(&[("profile_current_password", "A senha atual está incorreta.")]);

    let unchanged = User::find(user.id).await?.expect("user should exist");
    assert_eq!(unchanged.email, user.email);

    Ok(())
}

#[laravel::test]
async fn profile_rejects_an_email_already_used_by_another_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = create!(User {
        name: "Outra Pessoa",
        email: "ocupado@example.com",
        password: "password",
    })
    .await?;

    app.post("/api/profile")
        .from("/perfil")
        .acting_as(&user)
        .json(serde_json::json!({
            "name": user.name,
            "email": other.email,
            "profile_current_password": "password"
        }))
        .await
        .assert_status(422)
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn users_can_change_their_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/profile/password")
        .from("/perfil")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "new-password-123"),
            ("password_confirmation", "new-password-123"),
        ])
        .await
        .assert_ok();

    app.post("/api/login")
        .json(serde_json::json!({ "email": user.email, "password": "new-password-123" }))
        .await
        .assert_ok()
        .assert_authenticated_as(&user);

    app.post("/api/login")
        .json(serde_json::json!({ "email": user.email, "password": "password" }))
        .await
        .assert_status(422)
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn password_changes_require_the_current_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/profile/password")
        .from("/perfil")
        .acting_as(&user)
        .json(serde_json::json!({
            "current_password": "wrong-password",
            "password": "new-password-123",
            "password_confirmation": "new-password-123"
        }))
        .await
        .assert_status(422)
        .assert_invalid_messages(&[("current_password", "A senha atual está incorreta.")]);

    Ok(())
}
