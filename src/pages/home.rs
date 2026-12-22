use dioxus::prelude::*;

use crate::api;
use crate::components::{ErrorState, PageSkeleton, PokedexChat};
use crate::types::HomeData;

#[component]
pub fn Home() -> Element {
    let resource = use_resource(|| async move { api::get::<HomeData>("/api/home").await });
    let snapshot = resource.read().clone();

    match snapshot {
        None => rsx! {
            document::Title { "Assistente Pokémon · Claudemon" }
            PageSkeleton {}
        },
        Some(Err(error)) => rsx! {
            document::Title { "Assistente Pokémon · Claudemon" }
            ErrorState {
                status: (error.status != 0).then_some(error.status),
                title: "Não foi possível carregar a página inicial".to_string(),
                description: Some(error.message),
            }
        },
        Some(Ok(data)) => rsx! {
            document::Title { "Assistente Pokémon · Claudemon" }
            PokedexChat { chat: data.chat, authenticated: data.authenticated }
        },
    }
}
