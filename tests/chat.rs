use app::models::{ChatConversation, ChatMessage, Pokemon, User};
use app::services::tools;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn reply(content: &str) -> Value {
    json!({
        "model": "@cf/test",
        "choices": [{ "message": { "content": content } }],
        "usage": { "prompt_tokens": 10, "completion_tokens": 5, "total_tokens": 15 }
    })
}

async fn seed_pokemon() -> laravel::Result<()> {
    create!(Pokemon {
        id: 25,
        name: "pikachu",
        image: "https://images.test/pikachu.png",
        shiny_image: None,
        height_m: 0.4,
        weight_kg: 6.0,
        base_experience: Some(112),
        source: "test",
        source_updated_at: laravel::now(),
        content_hash: "seed",
    })
    .await?;

    Ok(())
}

#[laravel::test]
async fn tools_are_registered_and_validate_arguments(_app: Application) -> laravel::Result<()> {
    seed_pokemon().await?;

    let definitions = tools::definitions();
    let names = definitions
        .as_array()
        .expect("definitions")
        .iter()
        .filter_map(|tool| tool.pointer("/function/name").and_then(Value::as_str))
        .collect::<Vec<_>>();
    assert_eq!(names.len(), 6);
    assert!(names.contains(&"search_pokemon"));
    assert!(names.contains(&"card_price"));
    assert!(names.contains(&"published_news"));
    assert!(names.contains(&"competitive_stats"));

    let result = tools::execute("search_pokemon", json!({ "query": "pika" })).await?;
    assert_eq!(result.name, "search_pokemon");
    assert_eq!(result.citations.len(), 1);
    assert!(result.citations[0].url.as_deref() == Some("/pokedex/pikachu"));

    assert!(tools::execute("drop_table", json!({})).await.is_err());
    assert!(tools::execute("search_pokemon", json!({})).await.is_err());

    Ok(())
}

#[laravel::test]
async fn the_chat_executes_registered_tools_and_exposes_citations(app: Application) -> laravel::Result<()> {
    seed_pokemon().await?;
    let _http = client::fake().with(
        "api.cloudflare.com/*",
        client::sequence()
            .push(json!({
                "model": "@cf/test",
                "choices": [{
                    "message": {
                        "content": null,
                        "tool_calls": [{
                            "id": "call_1",
                            "type": "function",
                            "function": {
                                "name": "search_pokemon",
                                "arguments": "{\"query\":\"pika\"}"
                            }
                        }]
                    }
                }]
            }))
            .push(reply("Encontrei o Pikachu na Pokédex.")),
    );
    let user = User::factory().create().await?;

    app.post("/chat")
        .acting_as(&user)
        .json(json!({ "message": "Me fale do Pikachu" }))
        .await
        .assert_redirect_to("/");

    let conversation = ChatConversation::query().first().await?.expect("conversation");
    let messages = ChatMessage::query()
        .filter(ChatMessage::conversation_id.eq(conversation.id))
        .order_by(ChatMessage::id)
        .get()
        .await?;
    assert_eq!(messages.len(), 2);
    let citations = messages[1].citations.as_ref().expect("citations");
    assert_eq!(citations.as_array().map(Vec::len), Some(1));

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Home")
        .has_count("chat.messages", 2)
        .satisfies("chat.messages.1.citations", |citations: Vec<Value>| {
            citations.len() == 1
        });

    Ok(())
}

#[laravel::test]
async fn authenticated_users_can_chat_and_history_is_persisted(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("api.cloudflare.com/*", reply("Olá, treinador!"));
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
async fn the_preview_direction_is_kept_after_a_reply(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("api.cloudflare.com/*", reply("Olá, treinador!"));
    let user = User::factory().create().await?;

    app.post("/chat")
        .acting_as(&user)
        .json(json!({ "message": "Oi", "direction": "b2" }))
        .await
        .assert_redirect_to("/?direction=b2");

    Ok(())
}

#[laravel::test]
async fn provider_errors_are_shown_without_a_fake_assistant_message(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("api.cloudflare.com/*", client::response().status(503));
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
    let _http = client::fake().with("api.cloudflare.com/*", client::failed_connection());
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
    let _http = client::fake().with("api.cloudflare.com/*", reply("ok"));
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
