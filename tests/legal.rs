use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_legal_pages_render(app: Application) {
    app.get("/privacidade")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "text/html")
        .assert_see("Claudemon");

    app.get("/termos")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "text/html")
        .assert_see("Claudemon");

    app.get("/cookies")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "text/html")
        .assert_see("Claudemon");

    app.get("/contato")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "text/html")
        .assert_see("Claudemon");
}

#[laravel::test]
async fn the_registration_page_renders_with_the_legal_notice(app: Application) {
    app.get("/").await.assert_ok().assert_see("Claudemon");
    app.get("/api/home")
        .await
        .assert_ok()
        .assert_json_path("authenticated", false);

    app.get("/register")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "text/html");
}

#[laravel::test]
async fn users_can_export_their_data(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/api/account/export").await.assert_redirect_to("/login");

    app.get("/api/account/export")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_download("dados-claudemon.json")
        .assert_see(&user.email);

    Ok(())
}

#[laravel::test]
async fn deleting_an_account_requires_password_and_confirmation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/account/delete")
        .acting_as(&user)
        .json(serde_json::json!({ "password": "wrong", "confirmation": "EXCLUIR" }))
        .await
        .assert_status(422)
        .assert_invalid(&["password"]);

    app.post("/api/account/delete")
        .acting_as(&user)
        .json(serde_json::json!({ "password": "password", "confirmation": "excluir" }))
        .await
        .assert_status(422)
        .assert_invalid(&["confirmation"]);

    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn users_can_delete_their_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/account/delete")
        .acting_as(&user)
        .json(serde_json::json!({ "password": "password", "confirmation": "EXCLUIR" }))
        .await
        .assert_ok()
        .assert_json_path("redirect", "/")
        .assert_guest();

    app.assert_database_count("users", 0).await;

    app.get("/perfil").await.assert_redirect_to("/login");

    Ok(())
}
