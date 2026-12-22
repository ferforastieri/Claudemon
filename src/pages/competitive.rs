use dioxus::prelude::*;

use crate::api;
use crate::components::icons::{ArrowLeftIcon, ChevronIcon, PlusIcon, TeamIcon};
use crate::components::{ErrorState, PageSkeleton, PokedexBack, PokedexPage, PokedexPageHead, PokedexSprite};
use crate::format::{format_competition_label, format_date, format_delta, format_month, format_number};
use crate::types::{
    CompetitiveDetail, CompetitiveIndexResponse, CompetitivePeriod, CompetitiveShowData, CompetitiveUsageRow,
};

fn format_delta_arrow(delta: Option<f64>) -> String {
    match delta {
        None => "—".to_string(),
        Some(value) => {
            let arrow = if value > 0.0 {
                "▲"
            } else if value < 0.0 {
                "▼"
            } else {
                "•"
            };
            let sign = if value > 0.0 { "+" } else { "" };
            format!("{arrow} {sign}{value:.2}")
        }
    }
}

fn usage_width(value: f64) -> String {
    format!("{:.0}%", (value * 2.0).clamp(3.0, 100.0))
}

fn unique_values(periods: &[CompetitivePeriod], pick: impl Fn(&CompetitivePeriod) -> String) -> Vec<String> {
    let mut values: Vec<String> = Vec::new();
    for period in periods {
        let value = pick(period);
        if !values.contains(&value) {
            values.push(value);
        }
    }
    values
}

#[component]
fn PokenavMap(selected: Option<CompetitivePeriod>) -> Element {
    let generation = selected
        .as_ref()
        .map(|period| period.generation.to_uppercase())
        .unwrap_or_else(|| "GEN".to_string());
    let format = selected
        .as_ref()
        .map(|period| format_competition_label(&period.format))
        .unwrap_or_else(|| "FORMATO".to_string());
    let rating = selected
        .as_ref()
        .map(|period| period.rating.clone())
        .unwrap_or_else(|| "RATING".to_string());
    let month = selected
        .as_ref()
        .map(|period| format_month(&period.month).to_uppercase())
        .unwrap_or_else(|| "MÊS".to_string());

    rsx! {
        figure { class: "dex-map-panel",
            figcaption { class: "dex-map-title", "MAPA DO RECORTE ATUAL" }
            div { class: "dex-map",
                svg {
                    view_box: "0 0 320 200",
                    shape_rendering: "crispEdges",
                    preserve_aspect_ratio: "xMidYMid slice",
                    class: "dex-map-art",
                    rect { width: "320", height: "200", fill: "#7ec8f0" }
                    path {
                        d: "M0 40h40v-8h24V16h32v16h24v-8h48v24h24v-8h32v24h24v-8h40v32h-24v24h24v24h-32v16h-24v24h-40v-8h-40v16H80v-24H40v-24H16v-32H0z",
                        fill: "#78c850",
                    }
                    path {
                        d: "M40 48h24v8H40zM96 32h24v8H96zM168 40h24v8h-24zM224 48h24v8h-24zM72 80h24v8H72zM136 88h32v8h-32zM200 96h24v8h-24zM96 120h24v8H96zM160 136h40v8h-40zM232 144h24v8h-24zM48 152h24v8H48z",
                        fill: "#5aa83c",
                    }
                    path {
                        d: "M0 112h16v8H0zM32 120h24v8H32zM120 56h16v8h-16zM176 72h24v8h-24zM240 88h16v8h-16zM88 168h32v8H88zM184 176h40v8h-40z",
                        fill: "#3f8f3a",
                    }
                    path {
                        d: "M24 64h96v4H24zM120 64h24v4h-24zM144 64h48v4h-48zM192 64h64v4h-64zM48 104h72v4H48zM120 104h40v4h-40zM160 104h96v4h-96zM64 144h56v4H64zM120 144h72v4h-72zM192 144h72v4h-72z",
                        fill: "#f0c020",
                    }
                    path {
                        d: "M16 32h112v4H16zM128 32h96v4h-96zM224 32h80v4h-80zM32 176h80v4H32zM112 176h96v4h-96zM208 176h96v4h-96z",
                        fill: "#e8a020",
                    }
                    path {
                        d: "M48 56h8v8h-8zM112 40h8v8h-8zM184 48h8v8h-8zM232 64h8v8h-8zM80 112h8v8h-8zM152 96h8v8h-8zM208 104h8v8h-8zM104 152h8v8h-8zM176 144h8v8h-8zM248 152h8v8h-8z",
                        fill: "#e03030",
                    }
                    path { d: "M56 48h24v24H56z", fill: "#f8f8f8" }
                    path { d: "M60 52h16v16H60z", fill: "#e03030" }
                    path { d: "M66 56h4v8h-4zM62 60h12v4H62z", fill: "#f8f8f8" }
                    path { d: "M152 88h16v16h-16z", fill: "#f8f8f8" }
                    path { d: "M156 92h8v8h-8z", fill: "#2060c0" }
                    path { d: "M156 92h8v4h-8z", fill: "#f8f8f8" }
                    path { d: "M152 80l8-8 8 8z", fill: "#ffffff" }
                }
                span { class: "dex-map-label dex-map-label-gen", {generation} }
                span { class: "dex-map-label dex-map-label-format", {format} }
                span { class: "dex-map-label dex-map-label-rating", {rating} }
                span { class: "dex-map-label dex-map-label-month", {month} }
                span { class: "dex-map-here", "VOCÊ ESTÁ AQUI" }
            }
            div { class: "dex-map-legend",
                span {
                    i { class: "dex-legend-dot dex-legend-city", aria_hidden: "true" }
                    " CIDADE"
                }
                span {
                    i { class: "dex-legend-dot dex-legend-route", aria_hidden: "true" }
                    " ROTA"
                }
                span {
                    i { class: "dex-legend-dot dex-legend-mark", aria_hidden: "true" }
                    " RECORTE"
                }
            }
        }
    }
}

#[component]
fn ContactRow(entry: CompetitiveUsageRow) -> Element {
    let delta = format_delta_arrow(entry.delta);
    let delta_class = if entry.delta.is_some_and(|value| value < 0.0) {
        "dex-contact-delta is-down"
    } else {
        "dex-contact-delta"
    };
    let width = usage_width(entry.usage);
    rsx! {
        li { class: "dex-contact",
            span { class: "dex-contact-rank", {format!("{:02}", entry.rank)} }
            span { class: "dex-contact-sprite",
                PokedexSprite {
                    id: entry.pokemon_id,
                    name: entry.name.clone(),
                    class: "dex-nav-sprite".to_string(),
                }
            }
            span { class: "dex-contact-name", {entry.name.clone()} }
            span { class: "dex-contact-usage",
                span { class: "dex-usage-track", aria_hidden: "true",
                    span { style: "width: {width}" }
                }
                strong { "{entry.usage:.2}%" }
            }
            span { class: delta_class, {delta} }
        }
    }
}

#[component]
fn ContactList(usage: Vec<CompetitiveUsageRow>, #[props(default)] limit: Option<usize>) -> Element {
    let items: Vec<CompetitiveUsageRow> = match limit {
        Some(limit) => usage.into_iter().take(limit).collect(),
        None => usage,
    };
    rsx! {
        ol { class: "dex-contact-list",
            for entry in items {
                ContactRow { key: "{entry.id}", entry }
            }
        }
    }
}

#[component]
fn CompetitiveIndexView(
    data: crate::types::CompetitiveIndexData,
    filters: crate::types::CompetitiveFilters,
) -> Element {
    let navigator = use_navigator();
    let selected = data.selected.clone();
    let initial_generation = if !filters.generation.is_empty() {
        filters.generation.clone()
    } else {
        selected
            .as_ref()
            .map(|period| period.generation.clone())
            .unwrap_or_default()
    };
    let initial_format = if !filters.format.is_empty() {
        filters.format.clone()
    } else {
        selected
            .as_ref()
            .map(|period| period.format.clone())
            .unwrap_or_default()
    };
    let initial_month = if !filters.month.is_empty() {
        filters.month.clone()
    } else {
        selected.as_ref().map(|period| period.month.clone()).unwrap_or_default()
    };
    let initial_rating = if !filters.rating.is_empty() {
        filters.rating.clone()
    } else {
        selected
            .as_ref()
            .map(|period| period.rating.clone())
            .unwrap_or_default()
    };

    let mut generation = use_signal(|| initial_generation);
    let mut format = use_signal(|| initial_format);
    let mut month = use_signal(|| initial_month);
    let mut rating = use_signal(|| initial_rating);
    let mut tab = use_signal(|| "map".to_string());

    let generations = unique_values(&data.periods, |period| period.generation.clone());
    let formats = unique_values(&data.periods, |period| period.format.clone());
    let months = unique_values(&data.periods, |period| period.month.clone());
    let ratings = unique_values(&data.periods, |period| period.rating.clone());

    let submit = move |event: FormEvent| {
        event.prevent_default();
        let mut params: Vec<String> = Vec::new();
        if !generation().is_empty() {
            params.push(format!("generation={}", urlencoding::encode(&generation())));
        }
        if !format().is_empty() {
            params.push(format!("format={}", urlencoding::encode(&format())));
        }
        if !month().is_empty() {
            params.push(format!("month={}", urlencoding::encode(&month())));
        }
        if !rating().is_empty() {
            params.push(format!("rating={}", urlencoding::encode(&rating())));
        }
        navigator.push(if params.is_empty() {
            "/competitivo".to_string()
        } else {
            format!("/competitivo?{}", params.join("&"))
        });
    };
    let clear = move |_| {
        generation.set(String::new());
        format.set(String::new());
        month.set(String::new());
        rating.set(String::new());
        navigator.push("/competitivo");
    };

    let meta = match &selected {
        Some(period) => format!(
            "{} · {}",
            format_competition_label(&period.format),
            format_month(&period.month).to_uppercase()
        ),
        None => "SEM RECORTE".to_string(),
    };
    let active_tab = tab();
    let selected_clone = selected.clone();

    rsx! {
        div { class: "dex-content-scroll",
            div { class: "dex-nav-page",
                PokedexPageHead {
                    title: "Competitivo".to_string(),
                    kicker: "POKéNAV · META E TIMES".to_string(),
                    meta: Some(meta),
                }

                div { class: "os-teams-hub",
                    div {
                        h2 { "Times competitivos" }
                        p { "Monte um time com EVs, golpes e itens ou veja seus times salvos. Times agora ficam dentro de Competitivo." }
                    }
                    div { class: "os-teams-actions",
                        Link { to: "/times/novo", class: "dex-btn dex-btn-a", PlusIcon { class: "os-icon-sm" }, "Montar time" }
                        Link { to: "/times", class: "dex-btn", TeamIcon { class: "os-icon-sm" }, "Ver meus times" }
                    }
                }

                nav { class: "dex-nav-tabs", aria_label: "Seções do PokéNav",
                    button {
                        r#type: "button",
                        class: if active_tab == "map" { "is-active" } else { "" },
                        aria_pressed: if active_tab == "map" { "true" } else { "false" },
                        onclick: move |_| tab.set("map".to_string()),
                        "MAPA"
                    }
                    button {
                        r#type: "button",
                        class: if active_tab == "calls" { "is-active" } else { "" },
                        aria_pressed: if active_tab == "calls" { "true" } else { "false" },
                        onclick: move |_| tab.set("calls".to_string()),
                        "CHAMADAS"
                    }
                    button {
                        r#type: "button",
                        class: if active_tab == "condition" { "is-active" } else { "" },
                        aria_pressed: if active_tab == "condition" { "true" } else { "false" },
                        onclick: move |_| tab.set("condition".to_string()),
                        "CONDIÇÃO"
                    }
                }

                div { class: "dex-nav-layout",
                    section { class: "dex-nav-main", aria_label: "Dados do PokéNav",
                        if active_tab == "map" {
                            PokenavMap { selected: selected_clone.clone() }
                            div { class: "dex-nav-summary",
                                div {
                                    p { class: "dex-nav-summary-label", "ROTA ATUAL" }
                                    p { class: "dex-nav-summary-value",
                                        if let Some(period) = selected_clone.clone() {
                                            {format!("{} · {}", format_competition_label(&period.format), format_month(&period.month))}
                                        } else {
                                            "Nenhum recorte"
                                        }
                                    }
                                    p { class: "dex-nav-summary-note",
                                        if let Some(period) = selected_clone.clone() {
                                            {format!(
                                                "{} batalhas · corte {} · rating {}",
                                                format_number(period.battles as f64, 0),
                                                period.cutoff,
                                                period.rating
                                            )}
                                        } else {
                                            { "Importe um recorte mensal para começar." }
                                        }
                                    }
                                }
                                div { class: "dex-nav-contacts",
                                    p { class: "dex-nav-summary-label", "CONTATOS" }
                                    ContactList { usage: data.usage.clone(), limit: Some(4) }
                                }
                            }
                        }

                        if active_tab == "calls" {
                            div { class: "dex-calls-panel",
                                div { class: "dex-calls-head",
                                    p { class: "dex-nav-summary-label", "MATCH CALL · USO MENSAL" }
                                    p { class: "dex-nav-summary-note",
                                        "{data.usage.len()} contatos no recorte. A barra representa o uso; a seta, a variação em pontos percentuais."
                                    }
                                }
                                ContactList { usage: data.usage.clone() }
                            }
                        }

                        if active_tab == "condition" {
                            div { class: "dex-condition-panel",
                                div { class: "dex-calls-head",
                                    p { class: "dex-nav-summary-label", "CONDIÇÃO · TOP 10" }
                                    p { class: "dex-nav-summary-note",
                                        "Quanto maior a barra, mais o Pokémon aparece no recorte selecionado."
                                    }
                                }
                                ol { class: "dex-condition-list",
                                    for entry in data.usage.iter().take(10) {
                                        li { key: "{entry.id}",
                                            span { class: "dex-condition-name", {entry.name.clone()} }
                                            span { class: "dex-condition-track", aria_hidden: "true",
                                                span { style: "width: {usage_width(entry.usage)}" }
                                            }
                                            span { class: "dex-condition-value", "{entry.usage:.2}%" }
                                        }
                                    }
                                }
                            }
                        }

                        if selected_clone.is_none() {
                            div { class: "dex-nav-empty",
                                p { class: "dex-nav-summary-label", "SEM DADOS" }
                                p { "Nenhum período competitivo. Importe um recorte mensal do Smogon para começar." }
                            }
                        }
                    }

                    aside { class: "dex-nav-side", aria_label: "Filtros do PokéNav",
                        form { id: "dex-nav-form", class: "dex-nav-filters", onsubmit: submit,
                            p { class: "dex-nav-side-title", "ROTA" }
                            div { class: "dex-nav-field",
                                label { r#for: "dex-nav-generation", "GERAÇÃO" }
                                select {
                                    id: "dex-nav-generation",
                                    value: "{generation}",
                                    onchange: move |event| generation.set(event.value()),
                                    option { value: "", "TODOS" }
                                    for value in generations {
                                        option { key: "{value}", value: "{value}", {value.clone()} }
                                    }
                                }
                            }
                            div { class: "dex-nav-field",
                                label { r#for: "dex-nav-format", "FORMATO" }
                                select {
                                    id: "dex-nav-format",
                                    value: "{format}",
                                    onchange: move |event| format.set(event.value()),
                                    option { value: "", "TODOS" }
                                    for value in formats {
                                        option { key: "{value}", value: "{value}", {format_competition_label(&value)} }
                                    }
                                }
                            }
                            div { class: "dex-nav-field",
                                label { r#for: "dex-nav-month", "MÊS" }
                                select {
                                    id: "dex-nav-month",
                                    value: "{month}",
                                    onchange: move |event| month.set(event.value()),
                                    option { value: "", "TODOS" }
                                    for value in months {
                                        option { key: "{value}", value: "{value}", {format_month(&value)} }
                                    }
                                }
                            }
                            div { class: "dex-nav-field",
                                label { r#for: "dex-nav-rating", "PONTUAÇÃO" }
                                select {
                                    id: "dex-nav-rating",
                                    value: "{rating}",
                                    onchange: move |event| rating.set(event.value()),
                                    option { value: "", "TODOS" }
                                    for value in ratings {
                                        option { key: "{value}", value: "{value}", {value.clone()} }
                                    }
                                }
                            }

                            div { class: "dex-nav-actions",
                                button { r#type: "submit", class: "dex-nav-action",
                                    span { class: "dex-button-face dex-button-a", "A" }
                                    "FILTRAR"
                                }
                                button { r#type: "button", class: "dex-nav-action", onclick: clear,
                                    span { class: "dex-button-face dex-button-b", "B" }
                                    "LIMPAR"
                                }
                            }

                            p { class: "dex-nav-source",
                                "Fonte: "
                                if let Some(period) = selected_clone.as_ref() {
                                    a { href: "{period.source_url}", target: "_blank", rel: "noreferrer", "Smogon" }
                                } else {
                                    "Smogon"
                                }
                            }
                        }

                        if let Some(period) = selected_clone.clone() {
                            div { class: "dex-nav-route-card",
                                p { class: "dex-nav-side-title", "DETALHES" }
                                dl {
                                    div { dt { "AMOSTRA" } dd { "{format_number(period.battles as f64, 0)}" } }
                                    div { dt { "CORTE" } dd { "{period.cutoff}" } }
                                    div { dt { "RATING" } dd { "{period.rating}" } }
                                    div { dt { "PERÍODO" } dd { {format_month(&period.month)} } }
                                }
                                Link {
                                    to: format!("/competitivo/{}", period.id),
                                    class: "dex-action-button dex-action-small",
                                    ChevronIcon {}
                                    "ABRIR DETALHE"
                                }
                            }
                        }
                    }
                }

                p { class: "dex-nav-note",
                    "Dados públicos do Smogon, com amostra e corte em cada recorte. A barra de uso é uma leitura do ranking, não uma previsão."
                }

                div { class: "dex-nav-bottom",
                    button { r#type: "submit", form: "dex-nav-form", class: "dex-nav-bottom-action",
                        span { class: "dex-button-face dex-button-a", "A" }
                        " FILTRAR"
                    }
                    button { r#type: "button", class: "dex-nav-bottom-action", onclick: clear,
                        span { class: "dex-button-face dex-button-b", "B" }
                        " LIMPAR"
                    }
                    span { class: "dex-nav-bottom-brand",
                        ArrowLeftIcon {}
                        " POKéMON NAVIGATOR"
                    }
                }

            }
        }
    }
}

#[component]
pub fn CompetitiveIndex(
    #[props(default)] generation: Option<String>,
    #[props(default)] format: Option<String>,
    #[props(default)] month: Option<String>,
    #[props(default)] rating: Option<String>,
) -> Element {
    let generation_filter = generation.unwrap_or_default();
    let format_filter = format.unwrap_or_default();
    let month_filter = month.unwrap_or_default();
    let rating_filter = rating.unwrap_or_default();

    let resource = use_resource(use_reactive!(|(
        generation_filter,
        format_filter,
        month_filter,
        rating_filter,
    )| async move {
        let path = format!(
            "/api/competitivo?{}",
            api::query_string(&[
                ("generation", &generation_filter),
                ("format", &format_filter),
                ("month", &month_filter),
                ("rating", &rating_filter),
            ])
        );
        api::get::<CompetitiveIndexResponse>(&path).await
    }));
    let snapshot = resource.read().clone();

    match snapshot {
        None => rsx! {
            document::Title { "Competitivo · Claudemon" }
            PageSkeleton {}
        },
        Some(Err(error)) => rsx! {
            document::Title { "Competitivo · Claudemon" }
            ErrorState {
                status: (error.status != 0).then_some(error.status),
                title: "Não foi possível carregar o competitivo".to_string(),
                description: Some(error.message),
            }
        },
        Some(Ok(response)) => rsx! {
            document::Title { "Competitivo · Claudemon" }
            CompetitiveIndexView { data: response.data, filters: response.filters }
        },
    }
}

#[component]
pub fn CompetitiveShow(usage: i64) -> Element {
    let resource = use_resource(use_reactive!(|(usage)| async move {
        api::get::<CompetitiveShowData>(&format!("/api/competitivo/{usage}")).await
    }));
    let snapshot = resource.read().clone();

    match snapshot {
        None => rsx! {
            document::Title { "Competitivo · Claudemon" }
            PageSkeleton {}
        },
        Some(Err(error)) => rsx! {
            document::Title { "Competitivo · Claudemon" }
            ErrorState {
                status: (error.status != 0).then_some(error.status),
                title: if error.is_not_found() { "Pokémon não encontrado no competitivo".to_string() } else { "Não foi possível carregar o detalhe".to_string() },
                description: Some(error.message),
            }
        },
        Some(Ok(response)) => {
            let data: CompetitiveDetail = response.data;
            let delta = format_delta(data.delta);
            let back = format!(
                "/competitivo?format={}&month={}&rating={}",
                urlencoding::encode(&data.snapshot.format),
                urlencoding::encode(&data.snapshot.month),
                urlencoding::encode(&data.snapshot.rating)
            );
            let title = data.name.to_uppercase();
            let document_title = format!("{} · Competitivo", data.name);
            let delta_class = if data.delta.is_some_and(|value| value < 0.0) {
                "dex-chip-alert"
            } else {
                ""
            };
            let delta_label = delta.unwrap_or_else(|| "SEM BASE".to_string());

            rsx! {
                document::Title { "{document_title}" }
                PokedexPage {
                    title,
                    kicker: "POKéNAV · DETALHE DE USO".to_string(),
                    meta: Some(format!("#{}", data.rank)),
                    PokedexBack { href: back.clone(), "Voltar ao PokéNav" }

                    div { class: "dex-panel",
                        div { class: "dex-hero-line",
                            span { class: "dex-sprite-frame",
                                PokedexSprite {
                                    id: data.pokemon_id,
                                    name: data.name.clone(),
                                    decorative: false,
                                    loading: "eager".to_string(),
                                    class: "dex-sprite".to_string(),
                                }
                            }
                            div { style: "min-width: 0",
                                p { class: "dex-meta",
                                    {format!("{} · {} · RATING {}", format_competition_label(&data.snapshot.format), format_month(&data.snapshot.month), data.snapshot.rating)}
                                }
                                p { class: "dex-section-title", style: "font-size: 16px; margin-top: 4px",
                                    "{data.usage:.2}% DE USO"
                                }
                                p { class: "dex-row-sub",
                                    "{format_number(data.raw_count as f64, 0)} usos em {format_number(data.snapshot.battles as f64, 0)} batalhas · corte {data.snapshot.cutoff}"
                                }
                            }
                        }

                        div { class: "dex-kpi-grid", style: "margin-top: 10px",
                            div { class: "dex-kpi",
                                span { "TENDÊNCIA" }
                                strong { class: delta_class, {delta_label} }
                            }
                            div { class: "dex-kpi",
                                span { "AMOSTRA" }
                                strong { {format_number(data.raw_count as f64, 0)} }
                            }
                            div { class: "dex-kpi",
                                span { "IMPORTADO" }
                                strong { {format_date(&data.snapshot.fetched_at).unwrap_or_default()} }
                            }
                        }

                        p { class: "dex-note",
                            "Dados públicos do Smogon. "
                            a { href: "{data.snapshot.source_url}", target: "_blank", rel: "noreferrer", class: "dex-link", "Abrir a fonte original" }
                            "."
                        }
                    }

                    if !data.groups.is_empty() {
                        div { class: "dex-grid dex-grid-2", style: "margin-top: 14px",
                            for group in data.groups.iter() {
                                section { key: "{group.kind}", class: "dex-panel",
                                    h2 { class: "dex-section-title", {group_label(&group.kind)} }
                                    div { class: "dex-list", style: "margin-top: 7px",
                                        for entry in group.entries.iter() {
                                            div { key: "{entry.name}", class: "dex-row",
                                                span { class: "dex-row-sub", style: "overflow-wrap: anywhere", {entry.name.clone()} }
                                                span { class: "dex-inline",
                                                    span { class: "dex-stat-track", style: "width: 86px", aria_hidden: "true",
                                                        span { class: "dex-stat-bar", style: "width: {entry.percent.clamp(0.0, 100.0):.2}%" }
                                                    }
                                                    strong { class: "dex-meta", "{entry.percent:.2}%" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        p { class: "dex-note", "Nenhum detalhe de uso disponível para este Pokémon." }
                    }

                    div { class: "dex-inline", style: "margin-top: 14px",
                        Link { to: back, class: "dex-btn dex-btn-a",
                            span { class: "dex-face", "B" }
                            "VOLTAR AO POKéNAV"
                        }
                    }
                }
            }
        }
    }
}

fn group_label(kind: &str) -> &'static str {
    match kind {
        "moves" => "Moves",
        "items" => "Itens",
        "abilities" => "Habilidades",
        "partners" => "Parceiros",
        "spreads" => "Spreads (natureza: EVs)",
        _ => "Detalhes",
    }
}
