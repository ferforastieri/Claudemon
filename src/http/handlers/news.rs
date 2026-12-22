use laravel::prelude::*;
use serde_json::{Value, json};

use crate::services::news;

const PER_PAGE: u32 = 12;

#[laravel::query]
pub struct NewsFilters {
    #[default]
    source: String,
    #[default]
    from: String,
    #[default]
    to: String,
    #[default = 1]
    #[validate(min_value(1))]
    page: u32,
}

pub async fn index(Query(filters): Query<NewsFilters>) -> laravel::Result<Json<Value>> {
    let listing = news::listing(&filters.source, &filters.from, &filters.to, filters.page, PER_PAGE).await?;
    let sources = news::sources().await?;

    Ok(Json(json!({
        "listing": listing,
        "sources": sources,
        "filters": {
            "source": filters.source,
            "from": filters.from,
            "to": filters.to,
        },
    })))
}

pub async fn show(Params(slug): Params<String>) -> laravel::Result<Json<Value>> {
    let article = news::detail(&slug).await?.ok_or_else(|| laravel::abort(404))?;

    Ok(Json(json!({ "article": article })))
}
