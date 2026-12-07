use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};

use crate::services::{pokedex, tcgdex};

pub async fn index() -> Page {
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

    inertia::render(
        "Home",
        props! {
            featuredPokemon => featured_pokemon,
            featuredCards => featured_cards,
        },
    )
}
