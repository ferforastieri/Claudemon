use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::services::tcgdex;

const PER_PAGE: u32 = 20;

#[laravel::query]
pub struct CardFilters {
    #[default]
    q: String,
    #[default = 1]
    #[validate(min_value(1))]
    page: u32,
}

pub async fn index(Query(filters): Query<CardFilters>) -> laravel::Result<Page> {
    let query = filters.q.trim();
    let listing = if query.is_empty() {
        tcgdex::latest(filters.page, PER_PAGE).await?
    } else {
        tcgdex::search(query, filters.page, PER_PAGE).await?
    };

    Ok(inertia::render(
        "Cards/Index",
        props! {
            listing,
            q => query,
        },
    ))
}
