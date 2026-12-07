use laravel::inertia::{self, Page, props};

use crate::services::{cards, pokedex};

pub async fn index() -> Page {
    let featured_pokemon = pokedex::featured().await.unwrap_or_else(|error| {
        tracing::warn!(error = %error, "failed to load featured pokemon");

        Vec::new()
    });
    let featured_cards = cards::featured().await.unwrap_or_else(|error| {
        tracing::warn!(error = %error, "failed to load featured cards");

        Vec::new()
    });

    inertia::render(
        "Home",
        props! {
            featuredPokemon => featured_pokemon,
            featuredCards => featured_cards,
        },
    )
}
