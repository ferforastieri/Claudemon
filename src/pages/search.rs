use dioxus::prelude::*;

use crate::api;
use crate::components::sprite::PokedexSprite;
use crate::components::{ErrorState, FocusInput, PageSkeleton, PokedexPage};
use crate::format::title_case;
use crate::types::{SearchIndexData, SearchItem};

const SUGGESTIONS: [&str; 4] = ["pikachu", "charizard", "notícias", "kingambit"];

#[component]
fn ResultThumb(item: SearchItem) -> Element {
    if let Some(pokemon_id) = item.pokemon_id {
        rsx! {
            span { class: "dex-sprite-frame",
                PokedexSprite {
                    id: Some(pokemon_id),
                    name: item.title.clone(),
                    class: "dex-sprite dex-sprite-sm".to_string(),
                }
            }
        }
    } else if let Some(image) = item.image.clone() {
        rsx! {
            img {
                src: "{image}",
                alt: "",
                style: "width: 38px; height: 38px; object-fit: cover; border: 2px solid #3e7365; border-radius: 7px",
            }
        }
    } else {
        rsx! {
            span { class: "dex-chip", "RECORTE" }
        }
    }
}

#[component]
fn ResultGroup(title: String, items: Vec<SearchItem>, all_href: String) -> Element {
    if items.is_empty() {
        return rsx! {};
    }
    rsx! {
        section { class: "dex-panel",
            div { class: "dex-panel-head",
                h2 { class: "dex-section-title", {title} }
                Link { to: all_href, class: "dex-meta dex-link", "VER TODOS" }
            }
            div { class: "dex-list",
                for item in items {
                    Link { key: "{item.url}", to: item.url.clone(), class: "dex-row",
                        span { style: "display: flex; align-items: center; gap: 9px; min-width: 0",
                            ResultThumb { item: item.clone() }
                            span { style: "min-width: 0",
                                span { class: "dex-row-sub", style: "display: block; font-weight: 700",
                                    {item.title.clone()}
                                }
                                span { class: "dex-meta", style: "display: block", {item.subtitle.clone()} }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn SearchIndex(#[props(default)] q: Option<String>) -> Element {
    let query = q.unwrap_or_default();
    let navigator = use_navigator();
    let mut value = use_signal(|| query.clone());
    let resource = use_resource(use_reactive!(|(query)| async move {
        let path = format!("/api/buscar?{}", api::query_string(&[("q", &query)]));
        api::get::<SearchIndexData>(&path).await
    }));
    let snapshot = resource.read().clone();

    let submit = move |event: FormEvent| {
        event.prevent_default();
        let term = value().trim().to_string();
        navigator.push(if term.is_empty() {
            "/buscar".to_string()
        } else {
            format!("/buscar?q={}", urlencoding::encode(&term))
        });
    };

    match snapshot {
        None => rsx! {
            document::Title { "Buscar · Ziken" }
            PageSkeleton {}
        },
        Some(Err(error)) => rsx! {
            document::Title { "Buscar · Ziken" }
            ErrorState {
                status: (error.status != 0).then_some(error.status),
                title: "Não foi possível concluir a busca".to_string(),
                description: Some(error.message),
            }
        },
        Some(Ok(data)) => {
            let query = data.query;
            let results = data.results;
            let total = results.pokemon.len() + results.cards.len() + results.news.len() + results.competitive.len();
            let encoded = urlencoding::encode(&query).to_string();
            let query = query.clone();
            let pokemon_results: Vec<SearchItem> = results
                .pokemon
                .into_iter()
                .map(|mut item| {
                    item.title = title_case(&item.title);
                    item
                })
                .collect();

            rsx! {
                document::Title { "Buscar · Ziken" }
                PokedexPage {
                    title: "BUSCA".to_string(),
                    kicker: "ÍNDICE DO ARQUIVO · TODAS AS FONTES".to_string(),
                    meta: Some("GLOBAL".to_string()),
                    div { class: "dex-panel",
                        form { class: "dex-search", style: "margin-top: 0", onsubmit: submit,
                            label { r#for: "dex-search-page", "BUSCAR NO SITE" }
                            div { class: "dex-search-box",
                                FocusInput {
                                    id: "dex-search-page",
                                    value: "{value}",
                                    placeholder: "pikachu, charizard, notícias, kingambit…",
                                    oninput: move |event: FormEvent| value.set(event.value()),
                                }
                                button { r#type: "submit", "BUSCAR" }
                            }
                        }
                        div { class: "dex-inline", style: "margin-top: 8px",
                            span { class: "dex-meta",
                                if query.is_empty() {
                                    "DIGITE UM TERMO PARA COMEÇAR"
                                } else {
                                    "{total} RESULTADOS NESTA PÁGINA"
                                }
                            }
                            if !query.is_empty() {
                                span { class: "dex-chip", "“{query}”" }
                            }
                        }
                        if query.is_empty() {
                            div { style: "margin-top: 10px",
                                p { class: "dex-meta", "SUGESTÕES DE BUSCA" }
                                div { class: "dex-inline", style: "margin-top: 5px",
                                    for suggestion in SUGGESTIONS {
                                        Link {
                                            key: "{suggestion}",
                                            to: format!("/buscar?q={}", urlencoding::encode(suggestion)),
                                            class: "dex-btn",
                                            {suggestion}
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if !query.is_empty() && total == 0 {
                        div { class: "dex-empty-box", style: "margin-top: 14px",
                            p { class: "dex-empty-box-title", "NENHUM RESULTADO" }
                            p { "Tente outro nome ou uma das sugestões abaixo." }
                            div { class: "dex-inline", style: "margin-top: 8px",
                                for suggestion in SUGGESTIONS {
                                    Link {
                                        key: "{suggestion}",
                                        to: format!("/buscar?q={}", urlencoding::encode(suggestion)),
                                        class: "dex-btn",
                                        {suggestion}
                                    }
                                }
                            }
                        }
                    }

                    if total > 0 {
                        div { class: "dex-grid dex-grid-2", style: "margin-top: 14px",
                            ResultGroup { title: "POKÉMON".to_string(), items: pokemon_results, all_href: format!("/pokedex?q={encoded}") }
                            ResultGroup { title: "CARTAS".to_string(), items: results.cards, all_href: format!("/cartas?q={encoded}") }
                            ResultGroup { title: "NOTÍCIAS".to_string(), items: results.news, all_href: "/noticias".to_string() }
                            ResultGroup { title: "COMPETITIVO".to_string(), items: results.competitive, all_href: "/competitivo".to_string() }
                        }
                    }
                }
            }
        }
    }
}
