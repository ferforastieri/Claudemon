use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::services::search;

#[laravel::query]
pub struct SearchFilters {
    #[default]
    q: String,
}

pub async fn index(Query(filters): Query<SearchFilters>) -> laravel::Result<Page> {
    let query = filters.q.trim();
    let results = search::search(query).await?;

    head::merge(
        Head::new()
            .title(if query.is_empty() {
                "Buscar".to_string()
            } else {
                format!("Buscar: {query}")
            })
            .description("Busca global por Pokémon, cartas, notícias e dados competitivos."),
    );

    Ok(inertia::render(
        "Search/Index",
        props! {
            query => query,
            results,
        },
    ))
}
