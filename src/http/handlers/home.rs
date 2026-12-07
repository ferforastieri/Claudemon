use laravel::auth::Auth;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};

use crate::models::User;
use crate::services::ai_chat;

pub async fn index(auth: Auth<User>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Assistente Pokémon").description(
        "Converse com o Claudemon sobre Pokémon, cartas, preços e dados competitivos, com fontes e histórico.",
    ));

    let (chat, authenticated) = match auth.user().await? {
        Some(user) => (ai_chat::load(user.id).await?, true),
        None => (None, false),
    };

    Ok(inertia::render(
        "Home",
        props! {
            chat,
            authenticated,
        },
    ))
}
