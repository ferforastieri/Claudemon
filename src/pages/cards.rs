use dioxus::prelude::*;

use crate::api;
use crate::components::tiles::variant_label;
use crate::components::{
    ErrorState, PageSkeleton, PokedexBack, PokedexLegalStrip, PokedexPage, PokedexPageHead, PriceHistoryChart,
    TradingCardTile, TypeBadge,
};
use crate::format::{format_date, format_money, title_case};
use crate::types::{Card, CardShowData, CardsIndexData};

fn cards_href(domain: &str, q: &str, page: u32) -> String {
    let mut params: Vec<String> = Vec::new();
    if domain == "pocket" {
        params.push("domain=pocket".to_string());
    }
    if !q.is_empty() {
        params.push(format!("q={}", urlencoding::encode(q)));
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
fn CardPocket(card: Card) -> Element {
    let href = format!("/cartas/{}", urlencoding::encode(&card.id));
    let usd = format_money(card.price_usd, "USD");
    let eur = format_money(card.price_eur, "EUR");
    let rarity = card.rarity.clone();
    rsx! {
        Link { to: href, class: "dex-card-pocket",
            span { class: "dex-pocket-frame",
                if let Some(image) = card.image.clone() {
                    img { src: "{image}", alt: "Carta {card.name}", loading: "lazy", decoding: "async" }
                } else {
                    span { class: "dex-pocket-empty",
                        span { class: "dex-pocket-ball", aria_hidden: "true",
                            span { class: "dex-pocket-ball-band" }
                            span { class: "dex-pocket-ball-center" }
                        }
                        "SEM IMAGEM"
                    }
                }
                if let Some(rarity) = rarity.clone() {
                    span { class: "dex-rarity-tag", {rarity} }
                }
            }
            span { class: "dex-card-menu",
                span { class: "dex-card-name", {title_case(&card.name)} }
                span { class: "dex-card-set", {card.set_name.clone()} }
                span { class: "dex-card-rarity", {rarity.unwrap_or_else(|| "Carta Pokémon".to_string())} }
                if usd.is_none() && eur.is_none() {
                    span { class: "dex-price-row",
                        span { "PREÇO" }
                        strong { "SEM DADOS" }
                    }
                }
                if let Some(usd) = usd {
                    span { class: "dex-price-row",
                        span { "TCG" }
                        strong { {usd} }
                    }
                }
                if let Some(eur) = eur {
                    span { class: "dex-price-row",
                        span { "CM" }
                        strong { {eur} }
                    }
                }
                span { class: "dex-card-open", aria_hidden: "true", "ABRIR CARTA ▶" }
            }
        }
    }
}

#[component]
pub fn CardsIndex(
    #[props(default)] q: Option<String>,
    #[props(default)] domain: Option<String>,
    #[props(default)] page: Option<u32>,
) -> Element {
    let query = q.unwrap_or_default();
    let selected_domain = match domain.as_deref() {
        Some("pocket") => "pocket",
        _ => "tcg",
    };
    let page_number = page.unwrap_or(1).max(1);
    let navigator = use_navigator();
    let mut value = use_signal(|| query.clone());
    let resource = use_resource(use_reactive!(|(query, selected_domain, page_number)| async move {
        let path = format!(
            "/api/cartas?{}",
            api::query_string(&[
                ("q", &query),
                ("domain", if selected_domain == "pocket" { "pocket" } else { "" }),
                ("page", &page_number.to_string()),
            ])
        );
        api::get::<CardsIndexData>(&path).await
    }));
    let snapshot = resource.read().clone();

    let submit = move |event: FormEvent| {
        event.prevent_default();
        let term = value().trim().to_string();
        let mut params: Vec<String> = Vec::new();
        if !term.is_empty() {
            params.push(format!("q={}", urlencoding::encode(&term)));
        }
        if selected_domain == "pocket" {
            params.push("domain=pocket".to_string());
        }
        navigator.push(if params.is_empty() {
            "/cartas".to_string()
        } else {
            format!("/cartas?{}", params.join("&"))
        });
    };

    match snapshot {
        None => rsx! {
            document::Title { "Cartas e preços · Claudemon" }
            PageSkeleton {}
        },
        Some(Err(error)) => rsx! {
            document::Title { "Cartas e preços · Claudemon" }
            ErrorState {
                status: (error.status != 0).then_some(error.status),
                title: "Não foi possível carregar as cartas".to_string(),
                description: Some(error.message),
            }
        },
        Some(Ok(data)) => {
            let listing = data.listing;
            let q_value = data.q;
            let domain_value = if listing.domain == "pocket" { "pocket" } else { "tcg" };
            let is_pocket = domain_value == "pocket";
            let release_date = listing.set_release_date.as_deref().and_then(format_date);
            let total = listing.total.unwrap_or(listing.items.len() as u32);
            let meta = format!("{total} ITENS");
            let set_name = listing.set_name.clone().unwrap_or_else(|| "Cartas Pokémon".to_string());
            let release_label = release_date
                .map(|date| format!("LANÇAMENTO {}", date.to_uppercase()))
                .unwrap_or_else(|| "CATÁLOGO PÚBLICO".to_string());
            let query_label = if q_value.is_empty() {
                "PREÇOS EM USD E EUR".to_string()
            } else {
                format!("BUSCA: {}", q_value.to_uppercase())
            };
            let current_q = q_value.clone();
            let has_items = !listing.items.is_empty();

            rsx! {
                document::Title { "Cartas e preços · Claudemon" }
                div { class: "dex-content-scroll",
                    div { class: "dex-cards",
                        PokedexPageHead {
                            title: "CARTAS".to_string(),
                            kicker: "ÁLBUM DE CARTAS · PREÇOS DE REFERÊNCIA".to_string(),
                            meta: Some(meta),
                            head: rsx! { div { class: "dex-cards-tools",
                                nav { class: "dex-tab-switch", aria_label: "Domínio de cartas",
                                    Link {
                                        to: cards_href("tcg", &current_q, 1),
                                        aria_current: (!is_pocket).then_some("page"),
                                        "TCG"
                                    }
                                    Link {
                                        to: cards_href("pocket", &current_q, 1),
                                        aria_current: is_pocket.then_some("page"),
                                        "POCKET"
                                    }
                                }
                                form { class: "dex-search dex-search-inline", onsubmit: submit,
                                    label { r#for: "dex-cards-search", "BUSCAR" }
                                    div { class: "dex-search-box",
                                        crate::components::icons::SearchIcon {}
                                        input {
                                            id: "dex-cards-search",
                                            value: "{value}",
                                            placeholder: "nome da carta (ex.: charizard)",
                                            oninput: move |event| value.set(event.value()),
                                        }
                                        button { r#type: "submit", "BUSCAR" }
                                    }
                                }
                            } }
                        }

                        div { class: "dex-set-strip",
                            span { class: "dex-set-name", {set_name} }
                            span { {release_label} }
                            span { {query_label} }
                        }

                        div { class: "dex-album",
                            for card in listing.items {
                                CardPocket { key: "{card.id}", card }
                            }
                        }

                        if !has_items {
                            p { class: "dex-dex-empty",
                                "Nenhuma carta encontrada. Tente o nome em inglês."
                            }
                        }

                        nav { class: "dex-pager", aria_label: "Paginação do catálogo",
                            if listing.has_previous {
                                Link {
                                    to: cards_href(domain_value, &current_q, listing.page.saturating_sub(1)),
                                    class: "dex-action-button dex-action-small",
                                    crate::components::icons::ArrowLeftIcon {}
                                    "ANTERIOR"
                                }
                            } else {
                                span { class: "dex-action-button dex-action-small is-disabled",
                                    crate::components::icons::ArrowLeftIcon {}
                                    "ANTERIOR"
                                }
                            }
                            span { class: "dex-pager-count",
                                "PÁGINA {listing.page}"
                                if let Some(pages) = listing.total_pages { " DE {pages}" }
                            }
                            if listing.has_next {
                                Link {
                                    to: cards_href(domain_value, &current_q, listing.page + 1),
                                    class: "dex-action-button dex-action-small",
                                    "PRÓXIMA"
                                    crate::components::icons::ArrowRightIcon {}
                                }
                            } else {
                                span { class: "dex-action-button dex-action-small is-disabled",
                                    "PRÓXIMA"
                                    crate::components::icons::ArrowRightIcon {}
                                }
                            }
                        }

                        PokedexLegalStrip {}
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
            document::Title { "Carta · Claudemon" }
            PageSkeleton {}
        },
        Some(Err(error)) => rsx! {
            document::Title { "Carta · Claudemon" }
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
                                        div { style: "display: grid; place-items: center; aspect-ratio: 63 / 88; border: 2px dashed #7a8d7f; border-radius: 7px; color: #40584c",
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
                                Link { to: "/buscar", class: "dex-btn", "BUSCAR CARTA" }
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
