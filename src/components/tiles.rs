use dioxus::prelude::*;

use crate::components::TypeBadge;
use crate::components::sprite::PokedexSprite;
use crate::format::{format_date, format_money, pokemon_number, title_case};
use crate::types::{Card, CardPricePoint, CardVariantDetail, PokemonSummary, TeamSlot};

#[component]
pub fn PokemonTile(pokemon: PokemonSummary) -> Element {
    let href = format!("/pokedex/{}", urlencoding::encode(&pokemon.name));
    let number = pokemon_number(pokemon.id);

    rsx! {
        Link { to: href, class: "dex-row",
            span { style: "display: flex; align-items: center; gap: 10px; min-width: 0",
                span { class: "dex-sprite-frame",
                    PokedexSprite {
                        id: Some(i64::from(pokemon.id)),
                        name: pokemon.name.clone(),
                        class: "dex-sprite",
                    }
                }
                span { style: "min-width: 0",
                    span { class: "dex-meta", "{number}" }
                    span { class: "dex-row-title", style: "display: block; margin-top: 2px",
                        {title_case(&pokemon.name)}
                    }
                    span { class: "dex-inline", style: "margin-top: 3px",
                        for kind in pokemon.types.iter() {
                            TypeBadge { key: "{kind}", kind: kind.clone() }
                        }
                    }
                }
            }
            span { class: "dex-meta", aria_hidden: "true", "ABRIR ▶" }
        }
    }
}

#[component]
pub fn TradingCardTile(card: Card) -> Element {
    let href = format!("/cartas/{}", urlencoding::encode(&card.id));
    let usd = format_money(card.price_usd, "USD");
    let eur = format_money(card.price_eur, "EUR");
    let updated = card.price_updated.as_deref().and_then(format_date);

    rsx! {
        Link { to: href, class: "dex-card-pocket",
            span { class: "dex-pocket-frame",
                if let Some(image) = card.image.clone() {
                    img { src: "{image}", alt: "{card.name}", loading: "lazy", decoding: "async" }
                } else {
                    span { class: "dex-pocket-empty", "SEM IMAGEM" }
                }
                if let Some(rarity) = card.rarity.clone() {
                    span { class: "dex-rarity-tag", {rarity} }
                }
            }

            span { class: "dex-card-menu",
                span { class: "dex-card-name", {title_case(&card.name)} }
                span { class: "dex-card-set",
                    if card.set_name.is_empty() { "coleção desconhecida" } else { "{card.set_name}" }
                }
                span { class: "dex-card-rarity",
                    {card.category.as_deref().map(title_case).unwrap_or_else(|| "Carta".to_string())}
                    if let Some(hp) = card.hp { " · {hp} HP" }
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
                if card.price_usd.is_none() && card.price_eur.is_none() {
                    span { class: "dex-price-row",
                        span { "PREÇO" }
                        strong { "SEM DADOS" }
                    }
                }

                span { class: "dex-card-open", aria_hidden: "true", "ABRIR CARTA ▶" }
                if let Some(updated) = updated {
                    span { class: "dex-meta", "ATUALIZADO EM {updated}" }
                }
            }
        }
    }
}

#[component]
pub fn Pagination(
    base_path: String,
    page: u32,
    has_previous: bool,
    has_next: bool,
    #[props(default)] params: Vec<(String, String)>,
) -> Element {
    if !has_previous && !has_next {
        return rsx! {};
    }

    let build = |next_page: u32| {
        let mut pairs = params.clone();
        pairs.retain(|(_, value)| !value.trim().is_empty());
        if next_page > 1 {
            pairs.push(("page".to_string(), next_page.to_string()));
        }
        if pairs.is_empty() {
            return base_path.clone();
        }
        let query = pairs
            .iter()
            .map(|(key, value)| format!("{}={}", key, urlencoding::encode(value)))
            .collect::<Vec<_>>()
            .join("&");
        format!("{}?{}", base_path, query)
    };

    let previous_href = build(page.saturating_sub(1));
    let next_href = build(page + 1);

    rsx! {
        nav { class: "dex-pager", aria_label: "Paginação",
            if has_previous {
                Link { to: previous_href, class: "dex-btn", "← ANTERIOR" }
            } else {
                span { class: "dex-btn", aria_disabled: "true", style: "opacity: 0.45", "← ANTERIOR" }
            }
            span { class: "dex-meta", "PÁGINA {page}" }
            if has_next {
                Link { to: next_href, class: "dex-btn", "PRÓXIMA →" }
            } else {
                span { class: "dex-btn", aria_disabled: "true", style: "opacity: 0.45", "PRÓXIMA →" }
            }
        }
    }
}

#[component]
pub fn TeamSlots(slots: Vec<TeamSlot>) -> Element {
    let stats = ["hp", "atk", "def", "spa", "spd", "spe"];
    rsx! {
        div { class: "dex-grid dex-grid-2",
            for slot in slots {
                section { key: "{slot.slot}", class: "dex-panel",
                    div { class: "dex-hero-line",
                        span { class: "dex-sprite-frame",
                            PokedexSprite {
                                id: slot.pokemon_id,
                                name: slot.species.clone(),
                                class: "dex-sprite",
                            }
                        }
                        div { style: "min-width: 0",
                            p { class: "dex-meta", "SLOT {slot.slot + 1}" }
                            h2 { class: "dex-row-title", style: "margin-top: 2px", {title_case(&slot.species)} }
                            p { class: "dex-row-sub", "{slot.item} · {slot.ability} · {slot.nature}" }
                        }
                    }

                    div { class: "dex-inline", style: "margin-top: 8px",
                        for item in slot.moves.iter().filter(|value| !value.is_empty()) {
                            span { key: "{item}", class: "dex-chip", {item.clone()} }
                        }
                    }

                    div { style: "margin-top: 8px",
                        for stat in stats {
                            {
                                let ev = slot.evs.get(stat).max(0) as f64;
                                let width = (ev / 252.0 * 100.0).clamp(0.0, 100.0);
                                rsx! {
                                    div { key: "{stat}", class: "dex-stat-row",
                                        span { {stat.to_uppercase()} }
                                        span { class: "dex-stat-track", aria_hidden: "true",
                                            span { class: "dex-stat-bar", style: "width: {width:.0}%" }
                                        }
                                        strong { "{slot.evs.get(stat)}" }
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
pub fn PriceHistoryChart(title: String, currency: String, points: Vec<CardPricePoint>) -> Element {
    if points.is_empty() {
        return rsx! {};
    }

    let width = 640.0_f64;
    let height = 200.0_f64;
    let padding = 36.0_f64;
    let values: Vec<f64> = points.iter().map(|point| point.amount).collect();
    let min = values.iter().copied().fold(f64::INFINITY, f64::min);
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let span = if (max - min).abs() < f64::EPSILON {
        (max * 0.1).max(1.0)
    } else {
        max - min
    };
    let low = (min - span * 0.1).max(0.0);
    let high = max + span * 0.1;
    let chart_width = width - padding * 2.0;
    let chart_height = height - padding * 2.0;
    let x = |index: usize| {
        if points.len() == 1 {
            width / 2.0
        } else {
            padding + (index as f64 / (points.len() - 1) as f64) * chart_width
        }
    };
    let y = |value: f64| height - padding - ((value - low) / (high - low).max(f64::EPSILON)) * chart_height;
    let coordinates = points
        .iter()
        .enumerate()
        .map(|(index, point)| format!("{},{}", x(index), y(point.amount)))
        .collect::<Vec<_>>()
        .join(" ");
    let first = &points[0];
    let last = &points[points.len() - 1];
    let stroke = if currency.eq_ignore_ascii_case("EUR") {
        "#8e1f2f"
    } else {
        "#17324a"
    };
    let title_id = format!("chart-{}", title.to_lowercase().replace(' ', "-"));
    let max_label = format_money(Some(max), &currency).unwrap_or_default();
    let min_label = format_money(Some(min), &currency).unwrap_or_default();
    let first_date = format_date(&first.observed_on).unwrap_or_else(|| first.observed_on.clone());
    let last_date = format_date(&last.observed_on).unwrap_or_else(|| last.observed_on.clone());
    let last_value = format_money(Some(last.amount), &currency).unwrap_or_default();
    let first_value = format_money(Some(first.amount), &currency).unwrap_or_default();

    rsx! {
        figure { class: "dex-panel",
            figcaption { class: "dex-section-title", {title} }
            p { class: "dex-meta", style: "margin-top: 4px",
                "{first_date} a {last_date} · último {last_value}"
            }

            svg { class: "mt-3 h-auto w-full", view_box: "0 0 640 200", role: "img",
                title { id: "{title_id}",
                    "Histórico de preço em {currency}: de {first_value} em {first_date} a {last_value} em {last_date}."
                }
                desc {
                    "{points.len()} ponto(s) de histórico. A tabela abaixo repete os mesmos dados."
                }
                for ratio in [0.0_f64, 0.25, 0.5, 0.75, 1.0] {
                    line {
                        key: "{ratio}",
                        x1: "{padding}",
                        x2: "{width - padding}",
                        y1: "{padding + chart_height * ratio}",
                        y2: "{padding + chart_height * ratio}",
                        stroke: "rgba(62,115,101,0.35)",
                        stroke_width: "1",
                        stroke_dasharray: if ratio == 0.0 || ratio == 1.0 { None } else { Some("3 4") },
                    }
                }
                text { x: "{padding}", y: "{padding - 10.0}", fill: "#40584c", font_family: "monospace", font_size: "11", {max_label} }
                text { x: "{padding}", y: "{height - padding + 20.0}", fill: "#40584c", font_family: "monospace", font_size: "11", {min_label} }
                if points.len() > 1 {
                    polyline {
                        points: "{coordinates}",
                        fill: "none",
                        stroke: "{stroke}",
                        stroke_width: "2.5",
                        stroke_linejoin: "round",
                        stroke_linecap: "round",
                    }
                }
                for (index, point) in points.iter().enumerate() {
                    circle {
                        key: "{point.observed_on}-{index}",
                        cx: "{x(index)}",
                        cy: "{y(point.amount)}",
                        r: "3.5",
                        fill: "{stroke}",
                        stroke: "#fffdf1",
                        stroke_width: "2",
                    }
                }
            }

            details { class: "mt-2 border-t border-rule pt-2",
                summary { class: "dex-link cursor-pointer", "Ver dados em tabela" }
                div { class: "mt-2 overflow-x-auto",
                    table { class: "ledger",
                        caption { class: "sr-only", "Histórico de preço em {currency}" }
                        thead {
                            tr {
                                th { scope: "col", "Data" }
                                th { scope: "col", class: "text-right", "Valor" }
                            }
                        }
                        tbody {
                            for point in points.iter() {
                                tr { key: "{point.observed_on}",
                                    td { {format_date(&point.observed_on).unwrap_or_else(|| point.observed_on.clone())} }
                                    td { class: "num", {format_money(Some(point.amount), &currency).unwrap_or_default()} }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn variant_label(variant: &CardVariantDetail) -> String {
    let parts = [&variant.kind, &variant.subtype, &variant.size, &variant.stamp]
        .into_iter()
        .filter_map(|part| part.as_deref())
        .filter(|part| !part.is_empty())
        .map(title_case)
        .collect::<Vec<_>>();

    if parts.is_empty() {
        "Padrão".to_string()
    } else {
        parts.join(" · ")
    }
}
