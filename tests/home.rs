use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn the_home_page_renders_the_chat_for_guests(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Home")
        .satisfies("authenticated", |authenticated: bool| !authenticated)
        .satisfies("chat", |chat: Option<Value>| chat.is_none())
        .satisfies("head", |head: Vec<String>| {
            head.iter().any(|tag| tag.contains("Assistente Pokémon"))
        });
}
