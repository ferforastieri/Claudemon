use dioxus::prelude::*;

use crate::api;

use crate::components::icons::{ArrowLeftIcon, ArrowRightIcon, ChevronIcon, SearchIcon};
use crate::components::{
    ErrorState, PageSkeleton, PokedexBack, PokedexLegalStrip, PokedexPage, PokedexPageHead, PokedexSprite, PokedexTypes,
};
use crate::format::{format_number, pokemon_number, stat_label, stat_percent, title_case};
use crate::types::{PokedexIndexData, PokemonShowData};

fn dex_href(q: &str, page: u32) -> String {
    let mut params: Vec<String> = Vec::new();
    if !q.is_empty() {
        params.push(format!("q={}", urlencoding::encode(q)));
    }
    if page > 1 {
        params.push(format!("page={page}"));
    }
    if params.is_empty() {
        "/pokedex".to_string()
    } else {
        format!("/pokedex?{}", params.join("&"))
    }
}

#[component]
pub fn PokedexIndex(#[props(default)] q: Option<String>, #[props(default)] page: Option<u32>) -> Element {
    let query = q.unwrap_or_default();
    let page_number = page.unwrap_or(1).max(1);
    let navigator = use_navigator();
    let mut value = use_signal(|| query.clone());
    let mut selected_id = use_signal(|| None::<i64>);
    let resource = use_resource(use_reactive!(|(query, page_number)| async move {
        let path = format!(
            "/api/pokedex?{}",
            api::query_string(&[("q", &query), ("page", &page_number.to_string())])
        );
        api::get::<PokedexIndexData>(&path).await
    }));
    let snapshot = resource.read().clone();

    let submit = move |event: FormEvent| {
        event.prevent_default();
        let term = value().trim().to_string();
        navigator.push(if term.is_empty() {
            "/pokedex".to_string()
        } else {
            format!("/pokedex?q={}", urlencoding::encode(&term))
        });
    };

    match snapshot {
        None => rsx! {
            document::Title { "Pokédex · Claudemon" }
            PageSkeleton {}
        },
        Some(Err(error)) => rsx! {
            document::Title { "Pokédex · Claudemon" }
            ErrorState {
                status: (error.status != 0).then_some(error.status),
                title: "Não foi possível carregar a Pokédex".to_string(),
                description: Some(error.message),
            }
        },
        Some(Ok(data)) => {
            let listing = data.listing;
            let q_value = data.q;
            let selected = listing
                .items
                .iter()
                .find(|pokemon| Some(i64::from(pokemon.id)) == selected_id())
                .or_else(|| listing.items.first())
                .cloned();
            let meta = format!(
                "{} {}",
                listing.total,
                if listing.total == 1 { "REGISTRO" } else { "REGISTROS" }
            );
            let total_pages = if listing.total_pages > 0 {
                listing.total_pages
            } else {
                1
            };

            rsx! {
                document::Title { "Pokédex · Claudemon" }
                div { class: "dex-content-scroll",
                    div { class: "dex-dex",
                        PokedexPageHead {
                            title: "POKéDEX".to_string(),
                            kicker: "ARQUIVO DE ESPÉCIMES · HOENN".to_string(),
                            meta: Some(meta),
                            head: rsx! { form { class: "dex-search", onsubmit: submit,
                                label { r#for: "dex-dex-search", "BUSCAR" }
                                div { class: "dex-search-box",
                                    SearchIcon {}
                                    input {
                                        id: "dex-dex-search",
                                        value: "{value}",
                                        placeholder: "nome em inglês (ex.: torchic)",
                                        oninput: move |event| value.set(event.value()),
                                    }
                                    button { r#type: "submit", "BUSCAR" }
                                }
                            } }
                        }

                        div { class: "dex-dex-layout",
                            aside { class: "dex-dex-stats", aria_label: "Resumo do arquivo",
                                div { class: "dex-ball", aria_hidden: "true",
                                    span { class: "dex-ball-top" }
                                    span { class: "dex-ball-band" }
                                    span { class: "dex-ball-center" }
                                }
                                div { class: "dex-dex-stat",
                                    span { "TOTAL" }
                                    strong { "{listing.total}" }
                                }
                                div { class: "dex-dex-stat",
                                    span { "PÁGINA" }
                                    strong { "{listing.page}/{total_pages}" }
                                }
                                p { class: "dex-dex-stat-note", "ORDEM NACIONAL" }
                            }

                            section { class: "dex-specimen-card", aria_label: "Prévia do espécime selecionado",
                                if let Some(selected) = selected.clone() {
                                    p { class: "dex-specimen-card-no", {format!("No.{:03}", selected.id)} }
                                    div { class: "dex-specimen-card-sprite",
                                        PokedexSprite {
                                            id: Some(i64::from(selected.id)),
                                            name: selected.name.clone(),
                                            class: "dex-dex-sprite dex-dex-sprite-large".to_string(),
                                        }
                                    }
                                    p { class: "dex-specimen-card-name", {title_case(&selected.name)} }
                                    PokedexTypes { types: selected.types.clone() }
                                    Link {
                                        to: format!("/pokedex/{}", urlencoding::encode(&selected.name)),
                                        class: "dex-action-button",
                                        "ABRIR FICHA"
                                        ArrowRightIcon {}
                                    }
                                } else {
                                    p { class: "dex-specimen-card-empty", "Nenhum espécime nesta página." }
                                }
                            }

                            section { class: "dex-dex-list-panel", aria_label: "Lista da Pokédex",
                                div { class: "dex-dex-list-head", aria_hidden: "true",
                                    span { "Nº" }
                                    span { "ESPÉCIME" }
                                    span { "TIPO" }
                                }
                                ol { class: "dex-dex-list",
                                    for pokemon in listing.items.iter() {
                                        {
                                            let is_selected = selected.as_ref().map(|item| item.id) == Some(pokemon.id);
                                            let row_class = if is_selected { "dex-dex-row is-selected" } else { "dex-dex-row" };
                                            let id_value = i64::from(pokemon.id);
                                            let name_encoded = urlencoding::encode(&pokemon.name).to_string();
                                            rsx! {
                                                li { key: "{pokemon.id}", onmouseenter: move |_| selected_id.set(Some(id_value)),
                                                    Link {
                                                        to: format!("/pokedex/{name_encoded}"),
                                                        class: row_class,
                                                        span { class: "dex-dex-cursor", aria_hidden: "true", ChevronIcon {} }
                                                        span { class: "dex-dex-no", {format!("No.{:03}", pokemon.id)} }
                                                        span { class: "dex-dex-row-sprite",
                                                            PokedexSprite {
                                                                id: Some(id_value),
                                                                name: pokemon.name.clone(),
                                                                class: "dex-dex-sprite".to_string(),
                                                            }
                                                        }
                                                        span { class: "dex-dex-name", {title_case(&pokemon.name)} }
                                                        PokedexTypes {
                                                            types: pokemon.types.clone(),
                                                            class: "dex-dex-row-types".to_string(),
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                if listing.items.is_empty() {
                                    p { class: "dex-dex-empty",
                                        "Nenhum registro encontrado. Tente o nome em inglês, como na PokéAPI."
                                    }
                                }
                                nav { class: "dex-pager", aria_label: "Paginação da Pokédex",
                                    if listing.has_previous {
                                        Link {
                                            to: dex_href(&q_value, listing.page.saturating_sub(1)),
                                            class: "dex-action-button dex-action-small",
                                            ArrowLeftIcon {}
                                            "ANTERIOR"
                                        }
                                    } else {
                                        span { class: "dex-action-button dex-action-small is-disabled",
                                            ArrowLeftIcon {}
                                            "ANTERIOR"
                                        }
                                    }
                                    span { class: "dex-pager-count",
                                        "PÁGINA {listing.page} DE {total_pages}"
                                    }
                                    if listing.has_next {
                                        Link {
                                            to: dex_href(&q_value, listing.page + 1),
                                            class: "dex-action-button dex-action-small",
                                            "PRÓXIMA"
                                            ArrowRightIcon {}
                                        }
                                    } else {
                                        span { class: "dex-action-button dex-action-small is-disabled",
                                            "PRÓXIMA"
                                            ArrowRightIcon {}
                                        }
                                    }
                                }
                            }
                        }

                        p { class: "dex-dex-note",
                            "A busca usa o nome em inglês, como na PokéAPI. Selecione uma linha para prévia e abra a ficha completa."
                        }
                        PokedexLegalStrip {}
                    }
                }
            }
        }
    }
}

#[component]
pub fn PokedexShow(pokemon: String) -> Element {
    let key = pokemon.clone();
    let resource = use_resource(use_reactive!(|(key)| async move {
        let encoded = urlencoding::encode(&key);
        api::get::<PokemonShowData>(&format!("/api/pokedex/{encoded}")).await
    }));
    let mut shiny = use_signal(|| false);
    let snapshot = resource.read().clone();

    match snapshot {
        None => rsx! {
            document::Title { "Pokémon · Claudemon" }
            PageSkeleton {}
        },
        Some(Err(error)) => rsx! {
            document::Title { "Pokémon · Claudemon" }
            ErrorState {
                status: (error.status != 0).then_some(error.status),
                title: if error.is_not_found() { "Pokémon não encontrado".to_string() } else { "Não foi possível carregar o Pokémon".to_string() },
                description: Some(error.message),
            }
        },
        Some(Ok(data)) => {
            let pokemon = data.pokemon;
            let number = pokemon_number(pokemon.id);
            let title = title_case(&pokemon.name).to_uppercase();
            let subtitle = format!("{} · Pokédex", title_case(&pokemon.name));

            rsx! {
                document::Title { "{subtitle}" }
                PokedexPage {
                    title,
                    kicker: "POKéDEX · FICHA DE ESPÉCIME".to_string(),
                    meta: Some(number.clone()),
                    PokedexBack { href: "/pokedex".to_string(), "Voltar ao índice" }

                    div { class: "dex-card-hero",
                        div {
                            div { class: "dex-panel dex-card-figure",
                                div { class: "dex-spread", style: "margin-bottom: 6px",
                                    span { class: "dex-meta", "{number}" }
                                    if pokemon.shiny_image.is_some() {
                                        button {
                                            r#type: "button",
                                            onclick: move |_| shiny.toggle(),
                                            aria_pressed: if shiny() { "true" } else { "false" },
                                            class: "dex-btn",
                                            span { class: if shiny() { "dex-chip dex-chip-ok" } else { "dex-chip" }, "SHINY" }
                                        }
                                    }
                                }
                                div { style: "display: grid; place-items: center; background: #e7f3e4; border: 2px solid #c8d8cb; border-radius: 10px; padding: 10px; min-height: 200px",
                                    PokedexSprite {
                                        id: Some(i64::from(pokemon.id)),
                                        name: pokemon.name.clone(),
                                        decorative: false,
                                        loading: "eager".to_string(),
                                        class: "dex-sprite dex-sprite-lg".to_string(),
                                    }
                                }
                                p { class: "dex-meta", style: "margin-top: 6px", "SPRITE LOCAL · POKéAPI" }
                            }
                            p { class: "dex-note",
                                "Dados de altura, peso, habilidades e estatísticas vêm da PokéAPI. O sprite usa o arquivo local quando disponível e cai no placeholder se a rede falhar."
                            }
                        }

                        article { class: "dex-panel",
                            div { class: "dex-inline", style: "margin-bottom: 8px",
                                PokedexTypes { types: pokemon.types.clone() }
                                if let Some(genus) = pokemon.genus.clone() {
                                    span { class: "dex-chip", {genus} }
                                }
                            }

                            if let Some(flavor) = pokemon.flavor_text.clone() {
                                p { class: "dex-meta", style: "margin: 8px 0 0", "TEXTO ORIGINAL DA POKéAPI" }
                                p { class: "dex-prose", style: "margin-top: 2px", {flavor} }
                            }

                            div { class: "dex-grid dex-grid-2", style: "margin-top: 12px",
                                div {
                                    h2 { class: "dex-section-title", "MEDIDAS" }
                                    dl { class: "dex-dl", style: "margin-top: 6px",
                                        dt { "ALTURA" }
                                        dd { "{format_number(pokemon.height_m, 1)} m" }
                                        dt { "PESO" }
                                        dd { "{format_number(pokemon.weight_kg, 1)} kg" }
                                        dt { "EXP. BASE" }
                                        dd {
                                            {pokemon.base_experience.map(|value| value.to_string()).unwrap_or_else(|| "—".to_string())}
                                        }
                                    }
                                }
                                div {
                                    h2 { class: "dex-section-title", "HABILIDADES" }
                                    ul { class: "dex-list", style: "margin-top: 6px",
                                        for ability in pokemon.abilities.iter() {
                                            li {
                                                key: "{ability.name}",
                                                class: "dex-row",
                                                style: "grid-template-columns: minmax(0, 1fr) auto",
                                                span { class: "dex-row-sub", {title_case(&ability.name)} }
                                                if ability.is_hidden {
                                                    span { class: "dex-chip", "OCULTA" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            h2 { class: "dex-section-title", style: "margin-top: 14px", "ESTATÍSTICAS BASE" }
                            div { style: "margin-top: 6px",
                                for stat in pokemon.stats.iter() {
                                    div { key: "{stat.name}", class: "dex-stat-row",
                                        span { {stat_label(&stat.name)} }
                                        span { class: "dex-stat-track", aria_hidden: "true",
                                            span { class: "dex-stat-bar", style: "width: {stat_percent(stat.value)}%" }
                                        }
                                        strong { "{stat.value}" }
                                    }
                                }
                            }

                            div { class: "dex-inline", style: "margin-top: 14px",
                                Link { to: "/pokedex", class: "dex-btn dex-btn-a",
                                    span { class: "dex-face", "A" }
                                    "VOLTAR AO ÍNDICE"
                                }
                                Link { to: "/buscar", class: "dex-btn", "BUSCAR OUTRO" }
                            }
                        }
                    }
                }
            }
        }
    }
}
