use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn unverified_users_see_the_notice_and_can_resend_the_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.get("/verify-email")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/VerifyEmail")
        .satisfies("email", |email: String| email == user.email);

    app.post("/verify-email")
        .from("/verify-email")
        .acting_as(&user)
        .await
        .assert_redirect_back();

    mail.assert_queued_where::<VerificationEmail>(|queued| queued.has_to(&user.email));

    Ok(())
}

#[laravel::test]
async fn users_can_verify_their_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/verify-email")
        .from("/verify-email")
        .acting_as(&user)
        .await
        .assert_redirect_back();

    let emails = mail.queued::<VerificationEmail>();
    let link = emails[0].mailable().url.clone();

    app.get(&link).acting_as(&user).await.assert_redirect_to("/perfil");

    let verified = User::find(user.id).await?.expect("user should exist");
    assert!(verified.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn expired_or_tampered_links_return_to_the_notice(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/verify-email")
        .from("/verify-email")
        .acting_as(&user)
        .await
        .assert_redirect_back();

    let emails = mail.queued::<VerificationEmail>();
    let link = emails[0].mailable().url.clone();

    app.get(format!("{link}x"))
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email");

    app.travel(61.minutes());

    app.get(&link)
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email");

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_login_before_verifying(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/verify-email")
        .from("/verify-email")
        .acting_as(&user)
        .await
        .assert_redirect_back();

    let emails = mail.queued::<VerificationEmail>();
    let link = emails[0].mailable().url.clone();

    app.get(&link).await.assert_redirect_to("/login");

    Ok(())
}
