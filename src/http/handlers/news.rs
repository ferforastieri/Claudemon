use laravel::head::{self, Head, OgImage, OgType};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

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

pub async fn index(Query(filters): Query<NewsFilters>) -> laravel::Result<Page> {
    let listing = news::listing(&filters.source, &filters.from, &filters.to, filters.page, PER_PAGE).await?;
    let sources = news::sources().await?;

    head::merge(
        Head::new()
            .title("Notícias")
            .description("Notícias de Pokémon com fonte, data e curadoria."),
    );

    Ok(inertia::render(
        "News/Index",
        props! {
            listing,
            sources,
            filters => props! {
                source => filters.source,
                from => filters.from,
                to => filters.to,
            },
        },
    ))
}

pub async fn show(Params(slug): Params<String>) -> laravel::Result<Page> {
    let article = news::detail(&slug).await?.ok_or_else(|| laravel::abort(404))?;

    let mut head = Head::new()
        .title(&article.title)
        .description(article.summary.clone().unwrap_or_else(|| article.title.clone()))
        .og_type(OgType::Article);

    if let Some(image) = article.image_url.as_deref() {
        head = head.og_image(OgImage::new(image).alt(&article.title));
    }

    head::merge(head);

    Ok(inertia::render("News/Show", props! { article }))
}
