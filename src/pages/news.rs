use dioxus::prelude::*;

use crate::api;
use crate::components::{ErrorState, PageSkeleton, Pagination, PokedexBack, PokedexPage};
use crate::format::{format_date, plain_text};
use crate::types::{NewsFilters, NewsIndexData, NewsShowData, NewsSource};

#[component]
fn NewsIndexView(listing: crate::types::NewsListing, sources: Vec<NewsSource>, filters: NewsFilters) -> Element {
    let navigator = use_navigator();
    let mut source = use_signal(|| filters.source.clone());
    let mut from = use_signal(|| filters.from.clone());
    let mut to = use_signal(|| filters.to.clone());

    let submit = move |event: FormEvent| {
        event.prevent_default();
        let mut params: Vec<String> = Vec::new();
        if !source().is_empty() {
            params.push(format!("source={}", urlencoding::encode(&source())));
        }
        if !from().is_empty() {
            params.push(format!("from={}", urlencoding::encode(&from())));
        }
        if !to().is_empty() {
            params.push(format!("to={}", urlencoding::encode(&to())));
        }
        navigator.push(if params.is_empty() {
            "/noticias".to_string()
        } else {
            format!("/noticias?{}", params.join("&"))
        });
    };
    let clear = move |_| {
        source.set(String::new());
        from.set(String::new());
        to.set(String::new());
        navigator.push("/noticias");
    };

    let has_filters = !source().is_empty() || !from().is_empty() || !to().is_empty();
    let plural = if listing.total == 1 { "NOTÍCIA" } else { "NOTÍCIAS" };
    let meta = format!("{} {plural}", listing.total);
    let page_label = format!(
        "PÁGINA {}{}",
        listing.page,
        if listing.total_pages > 0 {
            format!(" DE {}", listing.total_pages)
        } else {
            String::new()
        }
    );
    let pagination_params = vec![
        ("source".to_string(), filters.source.clone()),
        ("from".to_string(), filters.from.clone()),
        ("to".to_string(), filters.to.clone()),
    ];

    rsx! {
        PokedexPage {
            title: "NOTÍCIAS".to_string(),
            kicker: "ARQUIVO DE RECORTES · CURADORIA".to_string(),
            meta: Some(meta),
            div { class: "dex-grid dex-grid-sidebar-left",
                aside { class: "dex-panel", style: "align-self: start",
                    h2 { class: "dex-section-title", "FILTRAR ARQUIVO" }
                    form { class: "dex-stack", style: "margin-top: 8px", onsubmit: submit,
                        label { class: "dex-field",
                            span { "FONTE" }
                            select {
                                value: "{source}",
                                class: "dex-select",
                                onchange: move |event| source.set(event.value()),
                                option { value: "", "Todas as fontes" }
                                for item in sources.iter() {
                                    option { key: "{item.id}", value: "{item.slug}", {item.name.clone()} }
                                }
                            }
                        }
                        label { class: "dex-field",
                            span { "DE" }
                            input {
                                r#type: "date",
                                value: "{from}",
                                class: "dex-input",
                                oninput: move |event| from.set(event.value()),
                            }
                        }
                        label { class: "dex-field",
                            span { "ATÉ" }
                            input {
                                r#type: "date",
                                value: "{to}",
                                class: "dex-input",
                                oninput: move |event| to.set(event.value()),
                            }
                        }
                        div { class: "dex-inline",
                            button { r#type: "submit", class: "dex-btn dex-btn-a",
                                span { class: "dex-face", "A" }
                                "FILTRAR"
                            }
                            if has_filters {
                                button { r#type: "button", class: "dex-btn", onclick: clear,
                                    span { class: "dex-face dex-face-b", "B" }
                                    "LIMPAR"
                                }
                            }
                        }
                    }
                }

                section { class: "dex-panel", aria_label: "Notícias publicadas",
                    div { class: "dex-panel-head",
                        h2 { class: "dex-section-title", "RECORTES PUBLICADOS" }
                        span { class: "dex-meta", {page_label} }
                    }

                    if !listing.items.is_empty() {
                        div { class: "dex-list", style: "margin-top: 8px",
                            for article in listing.items {
                                Link {
                                    key: "{article.id}",
                                    to: format!("/noticias/{}", urlencoding::encode(&article.slug)),
                                    class: "dex-row",
                                    span { style: "min-width: 0",
                                        span { class: "dex-meta",
                                            {article.source_name.clone()}
                                            " · "
                                            {format_date(&article.published_at).unwrap_or_default()}
                                        }
                                        span { class: "dex-row-title", style: "display: block; margin-top: 3px",
                                            {article.title.clone()}
                                        }
                                        if let Some(summary) = plain_text(article.summary.as_deref()) {
                                            span { class: "dex-row-sub", style: "display: block", {summary} }
                                        }
                                    }
                                    if let Some(image) = article.image_url.clone() {
                                        img {
                                            src: "{image}",
                                            alt: "",
                                            loading: "lazy",
                                            style: "width: 96px; height: 66px; object-fit: cover; border: 2px solid #3e7365; border-radius: 8px",
                                        }
                                    } else {
                                        span { class: "dex-chip", "RECORTE" }
                                    }
                                }
                            }
                        }
                    } else {
                        div { class: "dex-empty-box", style: "margin-top: 8px",
                            p { class: "dex-empty-box-title", "NENHUM RECORTE ENCONTRADO" }
                            p { "Ajuste os filtros ou volte mais tarde. Só aparecem matérias aprovadas." }
                        }
                    }

                    Pagination {
                        base_path: "/noticias".to_string(),
                        page: listing.page,
                        has_previous: listing.has_previous,
                        has_next: listing.has_next,
                        params: pagination_params,
                    }
                }
            }
        }
    }
}

#[component]
pub fn NewsIndex(
    #[props(default)] source: Option<String>,
    #[props(default)] from: Option<String>,
    #[props(default)] to: Option<String>,
    #[props(default)] page: Option<u32>,
) -> Element {
    let source_filter = source.unwrap_or_default();
    let from_filter = from.unwrap_or_default();
    let to_filter = to.unwrap_or_default();
    let page_number = page.unwrap_or(1).max(1);

    let resource = use_resource(use_reactive!(
        |(source_filter, from_filter, to_filter, page_number)| async move {
            let path = format!(
                "/api/noticias?{}",
                api::query_string(&[
                    ("source", &source_filter),
                    ("from", &from_filter),
                    ("to", &to_filter),
                    ("page", &page_number.to_string()),
                ])
            );
            api::get::<NewsIndexData>(&path).await
        }
    ));
    let snapshot = resource.read().clone();

    match snapshot {
        None => rsx! {
            document::Title { "Notícias · Claudemon" }
            PageSkeleton {}
        },
        Some(Err(error)) => rsx! {
            document::Title { "Notícias · Claudemon" }
            ErrorState {
                status: (error.status != 0).then_some(error.status),
                title: "Não foi possível carregar as notícias".to_string(),
                description: Some(error.message),
            }
        },
        Some(Ok(data)) => rsx! {
            document::Title { "Notícias · Claudemon" }
            NewsIndexView { listing: data.listing, sources: data.sources, filters: data.filters }
        },
    }
}

#[component]
pub fn NewsShow(slug: String) -> Element {
    let key = slug.clone();
    let resource = use_resource(use_reactive!(|(key)| async move {
        let encoded = urlencoding::encode(&key);
        api::get::<NewsShowData>(&format!("/api/noticias/{encoded}")).await
    }));
    let snapshot = resource.read().clone();

    match snapshot {
        None => rsx! {
            document::Title { "Notícia · Claudemon" }
            PageSkeleton {}
        },
        Some(Err(error)) => rsx! {
            document::Title { "Notícia · Claudemon" }
            ErrorState {
                status: (error.status != 0).then_some(error.status),
                title: if error.is_not_found() { "Notícia não encontrada".to_string() } else { "Não foi possível carregar a notícia".to_string() },
                description: Some(error.message),
            }
        },
        Some(Ok(data)) => {
            let article = data.article;
            let summary_text = plain_text(article.summary.as_deref());
            let body_text = plain_text(article.content.as_deref());
            let has_full_body = body_text
                .as_ref()
                .zip(summary_text.as_ref())
                .is_some_and(|(body, summary)| body.chars().count() > summary.chars().count() + 40);
            let document_title = format!("{} · Notícias", article.title);
            let source_upper = article.source_name.to_uppercase();

            rsx! {
                document::Title { "{document_title}" }
                PokedexPage {
                    title: "RECORTE".to_string(),
                    kicker: "ARQUIVO DE NOTÍCIAS · FONTE ORIGINAL".to_string(),
                    meta: Some(article.source_name.clone()),
                    PokedexBack { href: "/noticias".to_string(), "Voltar aos recortes" }

                    div { class: "dex-grid dex-grid-sidebar",
                        article { class: "dex-panel",
                            p { class: "dex-meta",
                                a { href: "{article.source_url}", target: "_blank", rel: "noreferrer", class: "dex-link", {article.source_name.clone()} }
                                " · "
                                {format_date(&article.published_at).unwrap_or_default()}
                                if let Some(author) = article.author.clone() {
                                    " · {author}"
                                }
                            }
                            h1 { class: "dex-section-title", style: "font-size: 18px; margin-top: 6px", {article.title.clone()} }

                            if let Some(summary) = summary_text.clone() {
                                p { class: "dex-prose", style: "font-size: 19px; color: #40584c", {summary} }
                            }

                            if let Some(image) = article.image_url.clone() {
                                figure { style: "margin: 10px 0",
                                    img {
                                        src: "{image}",
                                        alt: "",
                                        style: "width: 100%; max-height: 300px; object-fit: cover; border: 2px solid #3e7365; border-radius: 10px",
                                    }
                                    figcaption { class: "dex-meta", style: "margin-top: 4px", "IMAGEM: {source_upper}" }
                                }
                            }

                            if has_full_body {
                                if let Some(content) = article.content.clone() {
                                    div { class: "dex-prose", dangerous_inner_html: "{content}" }
                                }
                            } else {
                                p { class: "dex-note",
                                    "A fonte publica apenas o resumo deste recorte. Leia a matéria completa na "
                                    a { href: "{article.url}", target: "_blank", rel: "noreferrer", class: "dex-link", "fonte original" }
                                    "."
                                }
                            }

                            p { class: "dex-meta", style: "margin-top: 10px",
                                "CONTEÚDO SANITIZADO NA INGESTÃO. A FONTE ORIGINAL É O REGISTRO COMPLETO."
                            }
                        }

                        aside { class: "dex-panel", style: "align-self: start",
                            h2 { class: "dex-section-title", "MAIS DE {source_upper}" }
                            if !article.related.is_empty() {
                                div { class: "dex-list", style: "margin-top: 8px",
                                    for related in article.related.iter() {
                                        Link {
                                            key: "{related.id}",
                                            to: format!("/noticias/{}", urlencoding::encode(&related.slug)),
                                            class: "dex-row",
                                            span { style: "min-width: 0",
                                                span { class: "dex-meta", {format_date(&related.published_at).unwrap_or_default()} }
                                                span { class: "dex-row-sub", style: "display: block; font-weight: 700", {related.title.clone()} }
                                            }
                                        }
                                    }
                                }
                            } else {
                                p { class: "dex-note", "Nenhum recorte relacionado desta fonte." }
                            }
                        }
                    }
                }
            }
        }
    }
}
