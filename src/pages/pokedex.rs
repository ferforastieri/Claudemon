use dioxus::prelude::*;

use crate::api;
use crate::components::{ErrorState, PageSkeleton, PokedexBack, PokedexSprite, PokedexTypes};
use crate::format::{format_number, pokemon_number, stat_label, stat_percent, title_case};
use crate::types::{PokedexIndexData, PokemonShowData};

#[component]
pub fn PokedexIndex() -> Element {
    let resource = use_resource(|| async move { api::get::<PokedexIndexData>("/api/pokedex").await });
    let snapshot = resource.read().clone();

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
            let meta = format!("{} POKÉMON", listing.total);
            rsx! {
                document::Title { "Pokédex · Claudemon" }
                div { class: "os-pokedex",
                    header { class: "os-page-head",
                        div {
                            p { class: "dex-page-kicker", "ARQUIVO DE ESPÉCIES · HOENN" }
                            h1 { "Pokédex" }
                            p { "Passe o mouse sobre um Pokémon para ver a carta dele. Clique para abrir a ficha completa com descrição, stats, moveset e cartas relacionadas." }
                        }
                        span { class: "os-page-meta", {meta} }
                    }

                    if listing.items.is_empty() {
                        div { class: "dex-empty-box",
                            p { class: "dex-empty-box-title", "NENHUM POKÉMON CATALOGADO" }
                            p { "Rode pokemon:sync para popular a Pokédex." }
                        }
                    } else {
                        div { class: "os-mon-grid",
                            for pokemon in listing.items.iter() {
                                {
                                    let id_value = i64::from(pokemon.id);
                                    let name_encoded = urlencoding::encode(&pokemon.name).to_string();
                                    let href = format!("/pokedex/{name_encoded}");
                                    let card = pokemon.card.clone();
                                    rsx! {
                                        Link { key: "{pokemon.id}", to: href, class: "os-mon",
                                            span { class: "os-mon-no", {pokemon_number(pokemon.id)} }
                                            span { class: "os-mon-art",
                                                PokedexSprite {
                                                    id: Some(id_value),
                                                    name: pokemon.name.clone(),
                                                    class: "os-mon-sprite".to_string(),
                                                    loading: "lazy".to_string(),
                                                }
                                            }
                                            span { class: "os-mon-name", {title_case(&pokemon.name)} }
                                            PokedexTypes {
                                                types: pokemon.types.clone(),
                                                class: "os-mon-types".to_string(),
                                            }
                                            span { class: "os-hover-card", aria_hidden: "true",
                                                if let Some(card) = card.clone() {
                                                    if let Some(image) = card.image.clone() {
                                                        img { src: "{image}", alt: "{card.name}", loading: "lazy", decoding: "async" }
                                                    } else {
                                                        span { class: "os-hover-fallback",
                                                            PokedexSprite {
                                                                id: Some(id_value),
                                                                name: pokemon.name.clone(),
                                                                class: "os-hover-sprite".to_string(),
                                                                loading: "lazy".to_string(),
                                                            }
                                                        }
                                                    }
                                                    b { {card.name.clone()} }
                                                    small {
                                                        {card.set_name.clone()}
                                                        if let Some(rarity) = card.rarity.clone() { " · {rarity}" }
                                                    }
                                                } else {
                                                    span { class: "os-hover-fallback",
                                                        PokedexSprite {
                                                            id: Some(id_value),
                                                            name: pokemon.name.clone(),
                                                            class: "os-hover-sprite".to_string(),
                                                            loading: "lazy".to_string(),
                                                        }
                                                    }
                                                    b { {title_case(&pokemon.name)} }
                                                    small { "Carta ainda não catalogada" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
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
            let related_cards = data.related_cards;
            let number = pokemon_number(pokemon.id);
            let title = title_case(&pokemon.name);
            let document_title = format!("{title} · Pokédex");

            rsx! {
                document::Title { "{document_title}" }
                div { class: "os-detail",
                    PokedexBack { href: "/pokedex".to_string(), "Voltar para a Pokédex" }
                    div { class: "os-detail-grid",
                        aside { class: "os-detail-card",
                            div { class: "dex-spread", style: "margin-bottom: 10px",
                                span { class: "dex-meta", {number} }
                                if let Some(genus) = pokemon.genus.clone() {
                                    span { class: "dex-chip", {genus} }
                                }
                            }
                            div { class: "os-detail-art",
                                PokedexSprite {
                                    id: Some(i64::from(pokemon.id)),
                                    name: pokemon.name.clone(),
                                    decorative: false,
                                    loading: "eager".to_string(),
                                    class: "os-detail-sprite".to_string(),
                                }
                            }
                            div { class: "os-detail-types", style: "margin-top: 12px",
                                PokedexTypes { types: pokemon.types.clone() }
                            }
                            if let Some(flavor) = pokemon.flavor_text.clone() {
                                p { class: "os-detail-flavor", {flavor} }
                            }
                        }

                        section { class: "os-detail-panel",
                            h1 { {title.clone()} }

                            div { class: "os-detail-facts",
                                div {
                                    h2 { "Medidas" }
                                    dl { class: "dex-dl",
                                        dt { "ALTURA" }
                                        dd { {format!("{} m", format_number(pokemon.height_m, 1))} }
                                        dt { "PESO" }
                                        dd { {format!("{} kg", format_number(pokemon.weight_kg, 1))} }
                                        dt { "EXP. BASE" }
                                        dd { {pokemon.base_experience.map(|value| value.to_string()).unwrap_or_else(|| "—".to_string())} }
                                    }
                                }
                                div {
                                    h2 { "Habilidades" }
                                    ul { class: "dex-list",
                                        for ability in pokemon.abilities.iter() {
                                            li { key: "{ability.name}", class: "dex-row", style: "grid-template-columns: minmax(0, 1fr) auto",
                                                span { class: "dex-row-sub", {title_case(&ability.name)} }
                                                if ability.is_hidden { span { class: "dex-chip", "OCULTA" } }
                                            }
                                        }
                                    }
                                }
                            }

                            div { class: "os-detail-section",
                                h2 { "Estatísticas base" }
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

                            div { class: "os-detail-section",
                                h2 { "Moveset" }
                                if pokemon.moves.is_empty() {
                                    p { class: "dex-section-sub", "Moveset não disponível para este Pokémon no momento." }
                                } else {
                                    div { class: "os-move-grid",
                                        for item in pokemon.moves.iter() {
                                            span { key: "{item.name}-{item.method}", class: "os-move",
                                                if let Some(level) = item.level { b { {format!("Nv.{level}")} } }
                                                {title_case(&item.name)}
                                                b { {title_case(&item.method)} }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    section { class: "os-detail-section", style: "margin-top: 22px",
                        div { class: "os-rail-head",
                            h2 { "Cartas relacionadas" }
                            Link { to: "/cartas", "Abrir coleções →" }
                        }
                        if related_cards.is_empty() {
                            p { class: "dex-section-sub", "Nenhuma carta catalogada para este Pokémon ainda." }
                        } else {
                            div { class: "os-related-grid",
                                for card in related_cards.iter() {
                                    {
                                        let href = format!("/cartas/{}", urlencoding::encode(&card.id));
                                        rsx! {
                                            Link { key: "{card.id}", to: href, class: "os-related-card",
                                                if let Some(image) = card.image.clone() {
                                                    img { src: "{image}", alt: "{card.name}", loading: "lazy", decoding: "async" }
                                                } else {
                                                    span { class: "os-hover-fallback",
                                                        PokedexSprite {
                                                            id: Some(i64::from(pokemon.id)),
                                                            name: pokemon.name.clone(),
                                                            class: "os-hover-sprite".to_string(),
                                                        }
                                                    }
                                                }
                                                b { {card.name.clone()} }
                                                small { {card.set_name.clone()} if let Some(rarity) = card.rarity.clone() { " · {rarity}" } }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
