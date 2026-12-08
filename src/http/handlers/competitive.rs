use laravel::auth::Auth;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::User;
use crate::services::{ai_chat, competitive};

#[laravel::query]
pub struct CompetitiveFilters {
    #[default]
    generation: String,
    #[default]
    format: String,
    #[default]
    month: String,
    #[default]
    rating: String,
    #[default]
    direction: String,
}

pub async fn index(auth: Auth<User>, Query(filters): Query<CompetitiveFilters>) -> laravel::Result<Page> {
    let (chat, authenticated) = if filters.direction == "b2" {
        match auth.user().await? {
            Some(user) => (ai_chat::load(user.id).await?, true),
            None => (None, false),
        }
    } else {
        (None, false)
    };
    let data = competitive::index(&filters.generation, &filters.format, &filters.month, &filters.rating).await?;

    head::merge(
        Head::new()
            .title("Competitivo")
            .description("Uso competitivo por geração, formato, mês e rating, com dados do Smogon."),
    );

    Ok(inertia::render(
        "Competitivo/Index",
        props! {
            data,
            filters => props! {
                generation => filters.generation,
                format => filters.format,
                month => filters.month,
                rating => filters.rating,
            },
            chat,
            authenticated,
        },
    ))
}

pub async fn show(Params(id): Params<i64>) -> laravel::Result<Page> {
    let data = competitive::detail(id).await?.ok_or_else(|| laravel::abort(404))?;

    head::merge(
        Head::new()
            .title(format!("{} · Competitivo", data.name))
            .description(format!(
                "Uso de {} em {} · {} · rating {}.",
                data.name, data.snapshot.format, data.snapshot.month, data.snapshot.rating
            )),
    );

    Ok(inertia::render("Competitivo/Show", props! { data }))
}
