use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_can_open_the_account_pages(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Login");

    app.get("/register")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Register");

    app.get("/forgot-password")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/ForgotPassword");
}

#[laravel::test]
async fn guests_are_redirected_from_protected_pages(app: Application) {
    app.get("/perfil").await.assert_redirect_to("/login").assert_guest();

    app.get("/verify-email").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_register_and_receive_a_verification_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    let response = app
        .post("/register")
        .form([
            ("name", "Fernando"),
            ("email", "Fernando@Example.com"),
            ("password", "password123"),
            ("password_confirmation", "password123"),
        ])
        .await;

    response.assert_redirect_to("/perfil").assert_authenticated();

    let user = User::query()
        .filter(User::email.eq("fernando@example.com"))
        .first()
        .await?
        .expect("registered user should exist");

    assert_eq!(user.name, "Fernando");
    assert!(user.email_verified_at.is_none());
    mail.assert_queued_where::<VerificationEmail>(|queued| queued.has_to("fernando@example.com"));

    app.get("/verify-email")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/VerifyEmail")
        .satisfies("email", |email: String| email == "fernando@example.com");

    Ok(())
}

#[laravel::test]
async fn registration_requires_unique_email_and_matching_password(app: Application) -> laravel::Result<()> {
    let _user = create!(User {
        name: "Existing",
        email: "taken@example.com",
        password: "password"
    })
    .await?;

    app.post("/register")
        .from("/register")
        .form([
            ("name", "Fernando"),
            ("email", "taken@example.com"),
            ("password", "password123"),
            ("password_confirmation", "password123"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    app.post("/register")
        .from("/register")
        .form([
            ("name", "Fernando"),
            ("email", "new@example.com"),
            ("password", "password123"),
            ("password_confirmation", "different"),
        ])
        .await
        .assert_redirect_back_with_errors(&["password"]);

    Ok(())
}

#[laravel::test]
async fn registration_messages_are_in_portuguese(app: Application) {
    app.post("/register")
        .from("/register")
        .form([
            ("name", ""),
            ("email", "not-an-email"),
            ("password", "short"),
            ("password_confirmation", "short"),
        ])
        .await
        .assert_redirect_back_with_errors(&["name", "email", "password"]);

    app.post("/register")
        .json(serde_json::json!({
            "name": "",
            "email": "not-an-email",
            "password": "short",
            "password_confirmation": "short"
        }))
        .await
        .assert_status(422)
        .assert_invalid_messages(&[("name", "Informe seu nome."), ("email", "Informe um e-mail válido.")]);
}

#[laravel::test]
async fn users_can_log_in_and_return_to_the_intended_page(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let redirect = app.get("/perfil").await;
    redirect.assert_redirect_to("/login");

    let response = app
        .post("/login")
        .with_cookies_from(&redirect)
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    response.assert_redirect_to("/perfil").assert_authenticated_as(&user);

    app.get("/perfil")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Account/Profile");

    Ok(())
}

#[laravel::test]
async fn invalid_credentials_show_a_portuguese_message(app: Application) -> laravel::Result<()> {
    let _user = User::factory().create().await?;

    app.post("/login")
        .from("/login")
        .json(serde_json::json!({ "email": "wrong@example.com", "password": "password" }))
        .await
        .assert_status(422)
        .assert_invalid_messages(&[("email", "E-mail ou senha incorretos.")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app.post("/logout").acting_as(&user).await;

    response.assert_redirect_to("/").assert_guest();

    app.get("/perfil")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/login");

    Ok(())
}
