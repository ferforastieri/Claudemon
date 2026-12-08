use laravel::auth::Auth;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::User;
use crate::services::ai_chat;
use crate::services::cards::{self, Domain};

const PER_PAGE: u32 = 20;

#[laravel::query]
pub struct CardFilters {
    #[default]
    q: String,
    #[default]
    domain: String,
    #[default = 1]
    #[validate(min_value(1))]
    page: u32,
    #[default]
    direction: String,
}

pub async fn index(auth: Auth<User>, Query(filters): Query<CardFilters>) -> laravel::Result<Page> {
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
    let domain = Domain::from_param(&filters.domain);
    let listing = cards::listing(domain, query, filters.page, PER_PAGE).await?;

    head::merge(
        Head::new()
            .title(if query.is_empty() {
                "Cartas e preços".to_string()
            } else {
                format!("Cartas: {query}")
            })
            .description("Coleção de cartas Pokémon com preços de referência em USD e EUR."),
    );

    Ok(inertia::render(
        "Cards/Index",
        props! {
            listing,
            q => query,
            chat,
            authenticated,
        },
    ))
}

pub async fn show(Params(card): Params<String>) -> laravel::Result<Page> {
    let card = cards::detail(&card).await?.ok_or_else(|| laravel::abort(404))?;

    Ok(inertia::render("Cards/Show", props! { card }))
}
