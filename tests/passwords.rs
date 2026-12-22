use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn forgot_password_never_reveals_whether_an_account_exists(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/api/forgot-password")
        .json(serde_json::json!({ "email": "missing@example.com" }))
        .await
        .assert_ok();

    mail.assert_nothing_sent();

    app.post("/api/forgot-password")
        .json(serde_json::json!({ "email": user.email }))
        .await
        .assert_ok();

    mail.assert_queued_where::<ResetPasswordEmail>(|queued| queued.has_to(&user.email));

    Ok(())
}

#[laravel::test]
async fn users_can_reset_their_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/api/forgot-password")
        .json(serde_json::json!({ "email": user.email }))
        .await
        .assert_ok();

    let emails = mail.queued::<ResetPasswordEmail>();
    let token = emails[0].mailable().token.clone();
    let reset_check = format!("/api/reset-password/{token}?email={}", user.email.replace('@', "%40"));
    app.get(&reset_check).await.assert_ok().assert_json_path("valid", true);

    app.post("/api/reset-password")
        .json(serde_json::json!({
            "token": token,
            "email": user.email,
            "password": "new-password-123",
            "password_confirmation": "new-password-123"
        }))
        .await
        .assert_ok()
        .assert_json_path("redirect", "/login");

    app.post("/api/login")
        .json(serde_json::json!({ "email": user.email, "password": "new-password-123" }))
        .await
        .assert_ok()
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn invalid_reset_tokens_are_rejected(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/api/forgot-password")
        .json(serde_json::json!({ "email": user.email }))
        .await
        .assert_ok();

    let emails = mail.queued::<ResetPasswordEmail>();
    let token = emails[0].mailable().token.clone();

    app.get(format!(
        "/api/reset-password/not-a-token?email={}",
        user.email.replace('@', "%40")
    ))
    .await
    .assert_ok()
    .assert_json_path("valid", false);

    app.post("/api/reset-password")
        .json(serde_json::json!({
            "token": "not-a-token",
            "email": user.email,
            "password": "new-password-123",
            "password_confirmation": "new-password-123"
        }))
        .await
        .assert_status(422)
        .assert_invalid(&["email"]);

    app.travel(61.minutes());

    app.post("/api/reset-password")
        .json(serde_json::json!({
            "token": token,
            "email": user.email,
            "password": "new-password-123",
            "password_confirmation": "new-password-123"
        }))
        .await
        .assert_status(422)
        .assert_invalid(&["email"]);

    Ok(())
}
