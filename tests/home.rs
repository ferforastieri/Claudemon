use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn the_home_endpoint_returns_the_guest_chat_state(app: Application) {
    app.get("/api/home")
        .await
        .assert_ok()
        .assert_json_path_where("authenticated", |authenticated: bool| !authenticated)
        .assert_json_path_where("chat", |chat: Option<Value>| chat.is_none());
}
