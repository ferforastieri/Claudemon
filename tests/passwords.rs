use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn forgot_password_never_reveals_whether_an_account_exists(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .from("/forgot-password")
        .form([("email", "missing@example.com")])
        .await
        .assert_redirect_back();

    mail.assert_nothing_sent();

    app.post("/forgot-password")
        .from("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect_back();

    mail.assert_queued_where::<ResetPasswordEmail>(|queued| queued.has_to(&user.email));

    Ok(())
}

#[laravel::test]
async fn users_can_reset_their_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .from("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect_back();

    let emails = mail.queued::<ResetPasswordEmail>();
    let token = emails[0].mailable().token.clone();
    let reset_page = format!("/reset-password/{token}?email={}", user.email.replace('@', "%40"));

    app.get(&reset_page)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/ResetPassword")
        .satisfies("valid", |valid: bool| valid);

    app.post("/reset-password")
        .from(&reset_page)
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "new-password-123"),
            ("password_confirmation", "new-password-123"),
        ])
        .await
        .assert_redirect_to("/login");

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password-123")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn invalid_reset_tokens_are_rejected(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .from("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect_back();

    let emails = mail.queued::<ResetPasswordEmail>();
    let token = emails[0].mailable().token.clone();

    app.get(format!(
        "/reset-password/not-a-token?email={}",
        user.email.replace('@', "%40")
    ))
    .await
    .assert_ok()
    .assert_inertia()
    .component("Auth/ResetPassword")
    .satisfies("valid", |valid: bool| !valid);

    app.post("/reset-password")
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

    app.post("/reset-password")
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
