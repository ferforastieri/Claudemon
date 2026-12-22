use dioxus::prelude::*;

use crate::api;
use crate::components::icons::CardsIcon;
use crate::components::tiles::variant_label;
use crate::components::{
    ErrorState, PageSkeleton, Pagination, PokedexBack, PokedexPage, PriceHistoryChart, TradingCardTile, TypeBadge,
};
use crate::format::{format_date, format_money, title_case};
use crate::types::{CardSetsData, CardShowData, CardsIndexData};

#[derive(Clone)]
enum CardsData {
    Sets(CardSetsData),
    Cards(CardsIndexData),
}

fn cards_href(set: &str, domain: &str, page: u32) -> String {
    let mut params: Vec<String> = Vec::new();
    if !set.is_empty() {
        params.push(format!("set={}", urlencoding::encode(set)));
    }
    if domain == "pocket" {
        params.push("domain=pocket".to_string());
    }
    if page > 1 {
        params.push(format!("page={page}"));
    }
    if params.is_empty() {
        "/cartas".to_string()
    } else {
        format!("/cartas?{}", params.join("&"))
    }
}

#[component]
pub fn CardsIndex(
    #[props(default)] set: Option<String>,
    #[props(default)] domain: Option<String>,
    #[props(default)] page: Option<u32>,
) -> Element {
    let selected_domain = match domain.as_deref() {
        Some("pocket") => "pocket",
        _ => "tcg",
    };
    let selected_set = set.unwrap_or_default();
    let page_number = page.unwrap_or(1).max(1);
    let domain_key = selected_domain.to_string();
    let set_key = selected_set.clone();
    let resource = use_resource(use_reactive!(|(set_key, domain_key, page_number)| async move {
        if set_key.trim().is_empty() {
            let path = format!(
                "/api/cartas/colecoes?{}",
                api::query_string(&[("domain", if domain_key == "pocket" { "pocket" } else { "" })])
            );
            api::get::<CardSetsData>(&path).await.map(CardsData::Sets)
        } else {
            let path = format!(
                "/api/cartas?{}",
                api::query_string(&[
                    ("set", &set_key),
                    ("domain", if domain_key == "pocket" { "pocket" } else { "" }),
                    ("page", &page_number.to_string()),
                ])
            );
            api::get::<CardsIndexData>(&path).await.map(CardsData::Cards)
        }
    }));
    let snapshot = resource.read().clone();

    match snapshot {
        None => rsx! {
            document::Title { "Cartas · Ziken" }
            PageSkeleton {}
        },
        Some(Err(error)) => rsx! {
            document::Title { "Cartas · Ziken" }
            ErrorState {
                status: (error.status != 0).then_some(error.status),
                title: "Não foi possível carregar as cartas".to_string(),
                description: Some(error.message),
            }
        },
        Some(Ok(CardsData::Sets(sets_data))) => {
            let domain_value = if sets_data.domain == "pocket" { "pocket" } else { "tcg" };
            let sets = sets_data.sets;
            rsx! {
                document::Title { "Cartas · Ziken" }
                div { class: "os-cards-page",
                    header { class: "os-page-head",
                        div {
                            p { class: "dex-page-kicker", "ÁLBUM DE CARTAS · COLEÇÕES" }
                            h1 { "Cartas" }
                            p { "Escolha uma coleção para ver todas as cartas dela, com imagens, raridade e preços de referência." }
                        }
                        span { class: "os-page-meta", {format!("{} COLEÇÕES", sets.len())} }
                    }
                    nav { class: "os-tabs", aria_label: "Domínio de cartas",
                        Link { to: "/cartas", class: if domain_value == "tcg" { "is-active" } else { "" }, "TCG" }
                        Link { to: "/cartas?domain=pocket", class: if domain_value == "pocket" { "is-active" } else { "" }, "Pocket" }
                    }
                    if sets.is_empty() {
                        div { class: "dex-empty-box",
                            p { class: "dex-empty-box-title", "NENHUMA COLEÇÃO CATALOGADA" }
                            p { "Rode cards:sync para popular o catálogo." }
                        }
                    } else {
                        div { class: "os-set-grid",
                            for set in sets.iter() {
                                {
                                    let href = cards_href(&set.id, domain_value, 1);
                                    rsx! {
                                        Link { key: "{set.id}", to: href, class: "os-set-card",
                                            span { class: "os-set-logo",
                                                if let Some(logo) = set.logo.clone() {
                                                    img { src: "{logo}", alt: "{set.name}", loading: "lazy", decoding: "async" }
                                                } else {
                                                    CardsIcon { class: "os-icon" }
                                                }
                                            }
                                            div { class: "os-set-copy",
                                                b { {set.name.clone()} }
                                                small {
                                                    if let Some(date) = set.release_date.clone() { {format_date(&date).unwrap_or_else(|| date.clone())} " · " }
                                                    if set.card_count == 1 { "1 carta" } else { {format!("{} cartas", set.card_count)} }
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
        Some(Ok(CardsData::Cards(data))) => {
            let listing = data.listing;
            let domain_value = if listing.domain == "pocket" { "pocket" } else { "tcg" };
            let set_id = selected_set.clone();
            let set_name = listing.set_name.clone().unwrap_or_else(|| "Coleção".to_string());
            let total = listing.total.unwrap_or(listing.items.len() as u32);
            rsx! {
                document::Title { "Cartas · Ziken" }
                div { class: "os-cards-page",
                    PokedexBack { href: cards_href("", domain_value, 1), "Voltar para coleções" }
                    header { class: "os-page-head",
                        div {
                            p { class: "dex-page-kicker", "COLEÇÃO · CARTAS" }
                            h1 { {set_name.clone()} }
                            p {
                                if total == 1 { "1 carta" } else { {format!("{} cartas", total)} }
                                if let Some(date) = listing.set_release_date.as_deref().and_then(format_date) { " · lançamento {date}" }
                            }
                        }
                        nav { class: "os-tabs",
                            Link { to: "/cartas", class: if domain_value == "tcg" { "is-active" } else { "" }, "TCG" }
                            Link { to: "/cartas?domain=pocket", class: if domain_value == "pocket" { "is-active" } else { "" }, "Pocket" }
                        }
                    }
                    if listing.items.is_empty() {
                        div { class: "dex-empty-box",
                            p { class: "dex-empty-box-title", "NENHUMA CARTA NESTA COLEÇÃO" }
                            p { "Rode cards:sync para sincronizar as cartas." }
                        }
                    } else {
                        div { class: "os-card-grid",
                            for card in listing.items.iter() {
                                {
                                    let href = format!("/cartas/{}", urlencoding::encode(&card.id));
                                    let price = format_money(card.price_usd, "USD")
                                        .or_else(|| format_money(card.price_eur, "EUR"))
                                        .unwrap_or_else(|| "Sem preço".to_string());
                                    rsx! {
                                        Link { key: "{card.id}", to: href, class: "os-card-tile",
                                            if let Some(image) = card.image.clone() {
                                                img { src: "{image}", alt: "{card.name}", loading: "lazy", decoding: "async" }
                                            } else {
                                                span { class: "os-hover-fallback", "SEM IMAGEM" }
                                            }
                                            b { {title_case(&card.name)} }
                                            small { {card.rarity.clone().unwrap_or_else(|| "Carta Pokémon".to_string())} }
                                            span { class: "os-card-price", {price} }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Pagination {
                        base_path: "/cartas".to_string(),
                        page: listing.page,
                        has_previous: listing.has_previous,
                        has_next: listing.has_next,
                        params: vec![
                            ("set".to_string(), set_id.clone()),
                            ("domain".to_string(), if domain_value == "pocket" { "pocket".to_string() } else { String::new() }),
                        ],
                    }
                }
            }
        }
    }
}

#[component]
pub fn CardsShow(card: String) -> Element {
    let key = card.clone();
    let resource = use_resource(use_reactive!(|(key)| async move {
        let encoded = urlencoding::encode(&key);
        api::get::<CardShowData>(&format!("/api/cartas/{encoded}")).await
    }));
    let snapshot = resource.read().clone();

    match snapshot {
        None => rsx! {
            document::Title { "Carta · Ziken" }
            PageSkeleton {}
        },
        Some(Err(error)) => rsx! {
            document::Title { "Carta · Ziken" }
            ErrorState {
                status: (error.status != 0).then_some(error.status),
                title: if error.is_not_found() { "Carta não encontrada".to_string() } else { "Não foi possível carregar a carta".to_string() },
                description: Some(error.message),
            }
        },
        Some(Ok(data)) => {
            let card = data.card;
            let has_prices = card.variants.iter().any(|variant| !variant.prices.is_empty());
            let has_history = !card.usd_history.is_empty() || !card.eur_history.is_empty();
            let release_date = card.set_release_date.as_deref().and_then(format_date);
            let meta = card.rarity.clone().unwrap_or_else(|| "CARTA".to_string());
            let local_or_set = card
                .local_id
                .as_ref()
                .map(|id| format!("#{id}"))
                .unwrap_or_else(|| card.set_id.clone());
            let caption = format!(
                "{} · {}",
                card.set_name,
                release_date.unwrap_or_else(|| "SEM DATA".to_string())
            );
            let title = format!("{} · Cartas", card.name);

            rsx! {
                document::Title { "{title}" }
                PokedexPage {
                    title: "FICHA DE CARTA".to_string(),
                    kicker: "ÁLBUM DE CARTAS · PREÇOS DE REFERÊNCIA".to_string(),
                    meta: Some(meta),
                    PokedexBack { href: "/cartas".to_string(), "Voltar ao catálogo" }

                    div { class: "dex-card-hero",
                        div {
                            figure { class: "dex-panel dex-card-figure",
                                div { class: "dex-spread",
                                    span { class: "dex-meta", {local_or_set} }
                                    span { class: "dex-chip", {card.rarity.clone().unwrap_or_else(|| "CARTA".to_string())} }
                                }
                                div { style: "margin-top: 8px",
                                    if let Some(image) = card.image.clone() {
                                        img { src: "{image}", alt: "{card.name}" }
                                    } else {
                                        div { style: "display: grid; place-items: center; aspect-ratio: 63 / 88; border: 2px dashed #7a8d7f; border-radius: 7px; color: #c8c2c0",
                                            "SEM IMAGEM"
                                        }
                                    }
                                }
                                figcaption { class: "dex-meta", style: "margin-top: 6px", {caption} }
                            }
                            p { class: "dex-meta", style: "margin-top: 8px",
                                "PREÇOS EM USD E EUR · SEM FRETE OU IMPOSTOS"
                            }
                        }

                        article { class: "dex-panel",
                            h1 { class: "dex-section-title", style: "font-size: 18px", {card.name.clone()} }
                            div { class: "dex-inline", style: "margin-top: 6px",
                                for kind in card.types.iter() {
                                    TypeBadge { key: "{kind}", kind: kind.clone() }
                                }
                            }

                            dl { class: "dex-dl", style: "margin-top: 12px",
                                div { style: "display: contents",
                                    dt { "COLEÇÃO" }
                                    dd { {card.set_name.clone()} }
                                }
                                div { style: "display: contents",
                                    dt { "RARIDADE" }
                                    dd { {card.rarity.clone().unwrap_or_else(|| "—".to_string())} }
                                }
                                div { style: "display: contents",
                                    dt { "CATEGORIA" }
                                    dd { {card.category.as_deref().map(title_case).unwrap_or_else(|| "—".to_string())} }
                                }
                                div { style: "display: contents",
                                    dt { "HP" }
                                    dd { {card.hp.map(|hp| hp.to_string()).unwrap_or_else(|| "—".to_string())} }
                                }
                                div { style: "display: contents",
                                    dt { "NÚMERO" }
                                    dd { {card.local_id.clone().unwrap_or_else(|| "—".to_string())} }
                                }
                            }

                            h2 { class: "dex-section-title", style: "margin-top: 14px", "PREÇOS POR VARIANTE" }
                            if has_prices {
                                ul { class: "dex-price-list", style: "margin-top: 6px",
                                    for variant in card.variants.iter() {
                                        if variant.prices.is_empty() {
                                            li { key: "{variant.key}-empty",
                                                div { class: "dex-price-row",
                                                    span { {variant_label(variant)} }
                                                    span { class: "dex-meta", "SEM PREÇO DE MERCADO" }
                                                }
                                            }
                                        } else {
                                            for price in variant.prices.iter() {
                                                li { key: "{variant.key}-{price.source}-{price.currency}",
                                                    div { class: "dex-price-row",
                                                        span { {variant_label(variant)} }
                                                        strong {
                                                            {format_money(Some(price.amount), &price.currency).unwrap_or_default()}
                                                        }
                                                        span { class: "dex-meta",
                                                            {if price.source == "tcgplayer" { "TCGplayer" } else { "Cardmarket" }}
                                                            " · {price.currency} · "
                                                            {format_date(&price.observed_on).unwrap_or_default()}
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                p { class: "dex-note", "Esta carta não tem preço de mercado disponível." }
                            }

                            div { class: "dex-inline", style: "margin-top: 14px",
                                Link { to: "/cartas", class: "dex-btn dex-btn-a",
                                    span { class: "dex-face", "A" }
                                    "VOLTAR AO CATÁLOGO"
                                }
                            }
                        }
                    }

                    section { style: "margin-top: 14px",
                        h2 { class: "dex-section-title", "HISTÓRICO DE PREÇOS" }
                        p { class: "dex-section-sub",
                            "Maior valor por dia entre as variantes, a partir dos snapshots sincronizados."
                        }
                        if has_history {
                            div { class: "dex-grid dex-grid-2", style: "margin-top: 8px",
                                if !card.usd_history.is_empty() {
                                    PriceHistoryChart {
                                        title: "TCGplayer · USD".to_string(),
                                        currency: "USD".to_string(),
                                        points: card.usd_history.clone(),
                                    }
                                }
                                if !card.eur_history.is_empty() {
                                    PriceHistoryChart {
                                        title: "Cardmarket · EUR".to_string(),
                                        currency: "EUR".to_string(),
                                        points: card.eur_history.clone(),
                                    }
                                }
                            }
                        } else {
                            p { class: "dex-note", "Sem histórico de preços para esta carta." }
                        }
                    }

                    if !card.related.is_empty() {
                        section { style: "margin-top: 14px",
                            h2 { class: "dex-section-title", "OUTRAS CARTAS DE {card.set_name.to_uppercase()}" }
                            div { class: "dex-grid dex-grid-3", style: "margin-top: 8px",
                                for related in card.related {
                                    TradingCardTile { key: "{related.id}", card: related }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
