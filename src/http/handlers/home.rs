use laravel::auth::Auth;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};

use crate::models::User;
use crate::services::{ai_chat, pokedex, tcgdex};

pub async fn index(auth: Auth<User>) -> laravel::Result<Page> {
    head::merge(
        Head::new()
            .title("Claudemon")
            .description("Pokédex, cartas, preços e estatísticas competitivas de Pokémon com fontes e curadoria."),
    );

    let featured_pokemon = pokedex::featured().await.unwrap_or_else(|error| {
        tracing::warn!(error = %error, "failed to load featured pokemon");

        Vec::new()
    });
    let featured_cards = tcgdex::featured().await.unwrap_or_else(|error| {
        tracing::warn!(error = %error, "failed to load featured cards");

        Vec::new()
    });

    let (chat, authenticated) = match auth.user().await? {
        Some(user) => (ai_chat::load(user.id).await?, true),
        None => (None, false),
    };

    Ok(inertia::render(
        "Home",
        props! {
            featuredPokemon => featured_pokemon,
            featuredCards => featured_cards,
            chat,
            authenticated,
        },
    ))
}
