use app::models::{ChatConversation, ChatMessage, User};
use laravel::http::client;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn reply(content: &str) -> Value {
    json!({
        "model": "@cf/test",
        "choices": [{ "message": { "content": content } }],
        "usage": { "prompt_tokens": 10, "completion_tokens": 5, "total_tokens": 15 }
    })
}

#[laravel::test]
async fn authenticated_users_can_chat_and_history_is_persisted(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("gateway.ai.cloudflare.com/*", reply("Olá, treinador!"));
    let user = User::factory().create().await?;

    app.post("/chat")
        .acting_as(&user)
        .json(json!({ "message": "Quem é o Pikachu?" }))
        .await
        .assert_redirect_to("/");

    app.assert_database_count("chat_conversations", 1).await;
    app.assert_database_count("chat_messages", 2).await;
    app.assert_database_has(
        "chat_messages",
        json!({ "role": "assistant", "content": "Olá, treinador!", "model": "@cf/test", "total_tokens": 15 }),
    )
    .await;

    let conversation = ChatConversation::query().first().await?.expect("conversation");
    let messages = ChatMessage::query()
        .filter(ChatMessage::conversation_id.eq(conversation.id))
        .order_by(ChatMessage::id)
        .get()
        .await?;
    assert_eq!(messages[0].role, "user");
    assert_eq!(messages[1].role, "assistant");

    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .satisfies("authenticated", |authenticated: bool| authenticated)
        .has_count("chat.messages", 2);

    Ok(())
}

#[laravel::test]
async fn provider_errors_are_shown_without_a_fake_assistant_message(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("gateway.ai.cloudflare.com/*", client::response().status(503));
    let user = User::factory().create().await?;

    app.post("/chat")
        .acting_as(&user)
        .json(json!({ "message": "Teste" }))
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .satisfies("chat_error", |error: Option<String>| error.is_some())
        .has_count("chat.messages", 1);

    app.assert_database_count("chat_messages", 1).await;
    app.assert_database_has("chat_messages", json!({ "role": "user" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn provider_timeouts_are_reported_truthfully(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("gateway.ai.cloudflare.com/*", client::failed_connection());
    let user = User::factory().create().await?;

    app.post("/chat")
        .acting_as(&user)
        .json(json!({ "message": "Teste" }))
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .satisfies("chat_error", |error: Option<String>| error.is_some());

    app.assert_database_count("chat_messages", 1).await;

    Ok(())
}

#[laravel::test]
async fn guests_cannot_chat_but_see_the_login_prompt(app: Application) {
    app.post("/chat")
        .form([("message", "Oi")])
        .await
        .assert_redirect_to("/login");

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .satisfies("authenticated", |authenticated: bool| !authenticated)
        .satisfies("chat", |chat: Option<Value>| chat.is_none());
}

#[laravel::test]
async fn oversized_messages_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let message = "x".repeat(2001);

    app.post("/chat")
        .acting_as(&user)
        .json(json!({ "message": message }))
        .await
        .assert_status(422)
        .assert_invalid(&["message"]);

    app.assert_database_count("chat_messages", 0).await;

    Ok(())
}

#[laravel::test]
async fn chat_has_a_per_user_rate_limit(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("gateway.ai.cloudflare.com/*", reply("ok"));
    let user = User::factory().create().await?;

    for _ in 0..10 {
        app.post("/chat")
            .acting_as(&user)
            .json(json!({ "message": "Oi" }))
            .await
            .assert_redirect_to("/");
    }

    app.post("/chat")
        .acting_as(&user)
        .json(json!({ "message": "Oi" }))
        .await
        .assert_status(429)
        .assert_header_present("retry-after");

    Ok(())
}
