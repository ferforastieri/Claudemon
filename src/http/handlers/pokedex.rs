use laravel::auth::Auth;
use laravel::head::{self, Head, OgImage};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::User;
use crate::services::{ai_chat, pokedex};

const PER_PAGE: u32 = 24;

#[laravel::query]
pub struct PokedexFilters {
    #[default]
    q: String,
    #[default = 1]
    #[validate(min_value(1))]
    page: u32,
    #[default]
    direction: String,
}

pub async fn index(auth: Auth<User>, Query(filters): Query<PokedexFilters>) -> laravel::Result<Page> {
    let query = filters.q.trim();
    let preview = matches!(filters.direction.as_str(), "a" | "b" | "c" | "b2");
    let (chat, authenticated) = if preview {
        match auth.user().await? {
            Some(user) => (ai_chat::load(user.id).await?, true),
            None => (None, false),
        }
    } else {
        (None, false)
    };
    let listing = pokedex::listing(query, filters.page, PER_PAGE).await?;

    head::merge(
        Head::new()
            .title(if query.is_empty() {
                "Pokédex".to_string()
            } else {
                format!("Pokédex: {query}")
            })
            .description("Explore Pokémon com tipos, imagens, habilidades e estatísticas."),
    );

    Ok(inertia::render(
        "Pokedex/Index",
        props! {
            listing,
            q => query,
            chat,
            authenticated,
        },
    ))
}

pub async fn show(Params(pokemon): Params<String>) -> laravel::Result<Page> {
    let pokemon = pokedex::find(&pokemon).await?.ok_or_else(|| laravel::abort(404))?;

    let mut head = Head::new().title(format!("{} · Pokédex", pokemon.name)).description(
        pokemon
            .genus
            .clone()
            .unwrap_or_else(|| format!("Detalhes de {} na Pokédex.", pokemon.name)),
    );

    if !pokemon.image.is_empty() {
        head = head.og_image(OgImage::new(&pokemon.image).alt(&pokemon.name));
    }

    head::merge(head);

    Ok(inertia::render("Pokedex/Show", props! { pokemon }))
}
