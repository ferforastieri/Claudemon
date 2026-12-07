use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::services::pokedex;

const PER_PAGE: u32 = 24;

#[laravel::query]
pub struct PokedexFilters {
    #[default]
    q: String,
    #[default = 1]
    #[validate(min_value(1))]
    page: u32,
}

pub async fn index(Query(filters): Query<PokedexFilters>) -> laravel::Result<Page> {
    let query = filters.q.trim();
    let listing = pokedex::listing(query, filters.page, PER_PAGE).await?;

    Ok(inertia::render(
        "Pokedex/Index",
        props! {
            listing,
            q => query,
        },
    ))
}

pub async fn show(Params(pokemon): Params<String>) -> laravel::Result<Page> {
    let pokemon = pokedex::find(&pokemon).await?.ok_or_else(|| laravel::abort(404))?;

    Ok(inertia::render("Pokedex/Show", props! { pokemon }))
}
