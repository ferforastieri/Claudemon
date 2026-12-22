use app::models::User;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn security_headers_are_present(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_header("x-content-type-options", "nosniff")
        .assert_header("x-frame-options", "DENY")
        .assert_header("referrer-policy", "strict-origin-when-cross-origin")
        .assert_header_present("content-security-policy")
        .assert_header_present("permissions-policy");
}

#[laravel::test]
async fn login_attempts_are_rate_limited(app: Application) {
    for _ in 0..5 {
        app.post("/api/login")
            .json(json!({ "email": "attacker@example.com", "password": "wrong" }))
            .await
            .assert_status(422);
    }

    app.post("/api/login")
        .json(json!({ "email": "attacker@example.com", "password": "wrong" }))
        .await
        .assert_status(429)
        .assert_header_present("retry-after");
}

#[laravel::test]
async fn oversized_bodies_are_rejected(app: Application) {
    let oversized = "x".repeat(1_100_000);

    app.post("/api/login")
        .json(json!({ "email": oversized, "password": "password" }))
        .await
        .assert_status(413);
}

#[laravel::test]
async fn internal_feed_urls_are_rejected(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    app.command(&format!("user:admin {}", admin.email))
        .await
        .assert_successful();
    let admin = User::find(admin.id).await?.expect("admin");

    app.post("/api/admin/sources")
        .from("/admin/noticias")
        .acting_as(&admin)
        .json(json!({
            "name": "Interno",
            "feed_url": "http://127.0.0.1/feed.xml",
            "site_url": "https://example.com"
        }))
        .await
        .assert_status(422)
        .assert_invalid(&["feed_url"]);

    app.assert_database_count("news_sources", 0).await;

    Ok(())
}
