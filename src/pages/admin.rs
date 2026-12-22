use std::collections::BTreeMap;

use dioxus::prelude::*;
use serde_json::json;

use crate::api;
use crate::components::layout::use_app_state;
use crate::components::{
    Button, ButtonKind, ErrorState, FormField, PageSkeleton, PokedexBack, PokedexPage, StatusBanner, Textarea,
};
use crate::format::{format_date, plain_text};
use crate::types::{AdminNewsIndexData, AdminNewsShowData, MutationResponse, NewsIngestionRun};

fn status_tone(status: &str) -> &'static str {
    match status {
        "published" | "succeeded" => "text-ink",
        "rejected" | "failed" => "text-margin",
        _ => "text-ink-soft",
    }
}

fn run_tone(run: &NewsIngestionRun) -> &'static str {
    if run.status == "succeeded" {
        "text-ink"
    } else if run.status == "failed" {
        "text-margin"
    } else {
        "text-ink-soft"
    }
}

#[component]
fn SourceRunStatus(run: Option<NewsIngestionRun>) -> Element {
    match run {
        None => rsx! { span { class: "text-ink-faint", "Sem execução" } },
        Some(run) => rsx! {
            span { class: format!("font-mono font-semibold uppercase {}", run_tone(&run)), {run.status.clone()} }
            p { class: "mt-1 text-ink-soft",
                "{run.items_found} itens · {run.created_count} criados · {run.skipped_count} ignorados · {run.failed_count} falhas"
            }
            if let Some(error) = run.error.clone() {
                p { class: "mt-1 max-w-sm text-margin", {error} }
            }
        },
    }
}

#[component]
pub fn AdminNewsIndex() -> Element {
    let mut state = use_app_state();
    let mut revision = use_signal(|| 0_u32);
    let resource = use_resource(use_reactive!(|(revision)| async move {
        let _ = revision;
        api::get::<AdminNewsIndexData>("/api/admin/news").await
    }));
    let mut name = use_signal(String::new);
    let mut feed_url = use_signal(String::new);
    let mut site_url = use_signal(String::new);
    let mut errors = use_signal(BTreeMap::<String, String>::new);
    let mut processing = use_signal(|| false);
    let snapshot = resource.read().clone();

    let submit_source = move |event: FormEvent| {
        event.prevent_default();
        if processing() {
            return;
        }
        processing.set(true);
        errors.set(BTreeMap::new());
        let body = json!({
            "name": name(),
            "feed_url": feed_url(),
            "site_url": if site_url().trim().is_empty() { serde_json::Value::Null } else { serde_json::Value::String(site_url()) },
        });
        spawn(async move {
            match api::post::<MutationResponse, _>("/api/admin/sources", &body).await {
                Ok(response) => {
                    if let Some(status) = response.status {
                        state.flash.set(Some(status));
                    }
                    name.set(String::new());
                    feed_url.set(String::new());
                    site_url.set(String::new());
                    revision += 1;
                }
                Err(failure) => errors.set(failure.errors.into_iter().collect()),
            }
            processing.set(false);
        });
    };

    let retry_source = EventHandler::new(move |source_id: i64| {
        spawn(async move {
            match api::post_empty::<MutationResponse>(&format!("/api/admin/sources/{source_id}/retry")).await {
                Ok(response) => {
                    if let Some(status) = response.status {
                        state.flash.set(Some(status));
                    }
                    revision += 1;
                }
                Err(failure) => state.flash.set(Some(failure.message)),
            }
        });
    });

    match snapshot {
        None => rsx! {
            document::Title { "Moderação de notícias · Ziken" }
            PageSkeleton {}
        },
        Some(Err(error)) => rsx! {
            document::Title { "Moderação de notícias · Ziken" }
            ErrorState {
                status: (error.status != 0).then_some(error.status),
                title: if error.status == 403 { "Acesso restrito a administradores".to_string() } else { "Não foi possível carregar a moderação".to_string() },
                description: Some(error.message),
            }
        },
        Some(Ok(data)) => {
            let status_message = (state.flash)();
            rsx! {
                document::Title { "Moderação de notícias · Ziken" }
                PokedexPage {
                    title: "ADMIN · NOTÍCIAS".to_string(),
                    kicker: "INGESTÃO E MODERAÇÃO · RASCUNHOS".to_string(),
                    meta: Some("ADMIN".to_string()),
                    div { class: "mt-4",
                        StatusBanner { message: status_message }
                    }

                    section { class: "mt-6",
                        h2 { class: "dex-section-title text-3xl leading-none", "Fontes monitoradas" }
                        p { class: "mt-1 text-sm text-ink-soft", "Feeds RSS/Atom e saúde da última execução." }

                        if !data.sources.is_empty() {
                            ul { class: "mt-3 space-y-3 sm:hidden",
                                for source in data.sources.iter() {
                                    {
                                        let last_run = data.runs.iter().find(|run| run.source_id == source.id).cloned();
                                        let source_id = source.id;
                                        rsx! {
                                            li { key: "{source.id}", class: "border border-rule bg-paper-light p-3",
                                                p { class: "font-semibold", {source.name.clone()} }
                                                a {
                                                    href: "{source.feed_url}",
                                                    target: "_blank",
                                                    rel: "noreferrer",
                                                    class: "link mt-0.5 block font-mono text-[0.68rem] break-all",
                                                    {source.feed_url.clone()}
                                                }
                                                dl { class: "mt-3 grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 gap-y-1 text-xs",
                                                    dt { class: "dex-meta", "Última execução" }
                                                    dd { class: "text-ink-soft",
                                                        {last_run.as_ref().and_then(|run| format_date(&run.started_at)).unwrap_or_else(|| "Nunca".to_string())}
                                                    }
                                                    dt { class: "dex-meta", "Resultado" }
                                                    dd { SourceRunStatus { run: last_run } }
                                                }
                                                button {
                                                    r#type: "button",
                                                    class: "btn mt-3 px-2 text-xs",
                                                    onclick: move |_| retry_source.call(source_id),
                                                    "Retry"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            div { class: "mt-3 hidden border-t-2 border-ink sm:block",
                                table { class: "ledger",
                                    thead {
                                        tr {
                                            th { scope: "col", "Fonte" }
                                            th { scope: "col", "Última execução" }
                                            th { scope: "col", "Resultado" }
                                            th { scope: "col", class: "text-right", "Ação" }
                                        }
                                    }
                                    tbody {
                                        for source in data.sources.iter() {
                                            {
                                                let last_run = data.runs.iter().find(|run| run.source_id == source.id).cloned();
                                                let source_id = source.id;
                                                rsx! {
                                                    tr { key: "{source.id}",
                                                        td {
                                                            p { class: "font-semibold", {source.name.clone()} }
                                                            a {
                                                                href: "{source.feed_url}",
                                                                target: "_blank",
                                                                rel: "noreferrer",
                                                                class: "link mt-0.5 block max-w-xs font-mono text-[0.68rem] break-all",
                                                                {source.feed_url.clone()}
                                                            }
                                                        }
                                                        td { class: "text-xs text-ink-soft",
                                                            {last_run.as_ref().and_then(|run| format_date(&run.started_at)).unwrap_or_else(|| "Nunca".to_string())}
                                                        }
                                                        td { class: "text-xs",
                                                            SourceRunStatus { run: last_run }
                                                        }
                                                        td { class: "text-right",
                                                            button {
                                                                r#type: "button",
                                                                class: "btn px-2 text-xs",
                                                                onclick: move |_| retry_source.call(source_id),
                                                                "Retry"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            p { class: "note mt-3", "Nenhuma fonte cadastrada." }
                        }

                        form {
                            onsubmit: submit_source,
                            class: "paper-sheet mt-4 grid gap-3 p-4 md:grid-cols-[1fr_1.4fr_1.4fr_auto]",
                            FormField {
                                label: "Nome".to_string(),
                                value: "{name}",
                                error: errors().get("name").cloned(),
                                required: true,
                                oninput: move |value| name.set(value),
                            }
                            FormField {
                                label: "Feed RSS/Atom".to_string(),
                                input_type: "url".to_string(),
                                value: "{feed_url}",
                                error: errors().get("feed_url").cloned(),
                                required: true,
                                oninput: move |value| feed_url.set(value),
                            }
                            FormField {
                                label: "Site (opcional)".to_string(),
                                input_type: "url".to_string(),
                                value: "{site_url}",
                                error: errors().get("site_url").cloned(),
                                oninput: move |value| site_url.set(value),
                            }
                            Button { kind: ButtonKind::Primary, button_type: "submit".to_string(), class: "btn-primary self-end", disabled: processing(), "Adicionar" }
                        }
                    }

                    section { class: "mt-8",
                        h2 { class: "dex-section-title text-3xl leading-none", "Rascunhos para revisão" }
                        if !data.drafts.is_empty() {
                            div { class: "mt-2 border-t border-rule",
                                for article in data.drafts {
                                    Link {
                                        key: "{article.id}",
                                        to: format!("/admin/noticias/{}", article.id),
                                        class: "block border-b border-rule py-3 hover:bg-torchic-soft/25",
                                        p { class: "dex-meta",
                                            {article.source_name.clone()}
                                            " · "
                                            {format_date(&article.published_at).unwrap_or_default()}
                                            " · "
                                            span { class: status_tone(&article.status), {article.status.clone()} }
                                        }
                                        h3 { class: "dex-section-title mt-1 text-2xl leading-none", {article.title.clone()} }
                                        if let Some(summary) = plain_text(article.summary.as_deref()) {
                                            p { class: "mt-1 line-clamp-2 text-sm text-ink-soft", {summary} }
                                        }
                                    }
                                }
                            }
                        } else {
                            p { class: "note mt-3", "Nenhum rascunho pendente." }
                        }
                    }

                    section { class: "mt-8",
                        h2 { class: "dex-section-title text-3xl leading-none", "Revisões recentes" }
                        if !data.recent.is_empty() {
                            div { class: "mt-2 border-t border-rule",
                                for article in data.recent {
                                    Link {
                                        key: "{article.id}",
                                        to: format!("/admin/noticias/{}", article.id),
                                        class: "flex flex-wrap items-baseline justify-between gap-2 border-b border-rule py-2 hover:bg-torchic-soft/25",
                                        span { class: "text-sm font-medium", {article.title.clone()} }
                                        span { class: format!("font-mono text-[0.6rem] font-semibold uppercase {}", status_tone(&article.status)), {article.status.clone()} }
                                    }
                                }
                            }
                        } else {
                            p { class: "mt-3 text-sm text-ink-faint", "Nenhuma revisão recente." }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn AdminNewsShow(article: i64) -> Element {
    let mut state = use_app_state();
    let mut revision = use_signal(|| 0_u32);
    let resource = use_resource(use_reactive!(|(article, revision)| async move {
        let _ = revision;
        api::get::<AdminNewsShowData>(&format!("/api/admin/news/{article}")).await
    }));
    let mut publish_note = use_signal(String::new);
    let mut reject_note = use_signal(String::new);
    let mut errors = use_signal(BTreeMap::<String, String>::new);
    let mut processing = use_signal(|| false);
    let snapshot = resource.read().clone();

    let publish = move |event: FormEvent| {
        event.prevent_default();
        if processing() {
            return;
        }
        processing.set(true);
        errors.set(BTreeMap::new());
        let body = json!({ "note": publish_note() });
        spawn(async move {
            match api::post::<MutationResponse, _>(&format!("/api/admin/news/{article}/publish"), &body).await {
                Ok(response) => {
                    if let Some(status) = response.status {
                        state.flash.set(Some(status));
                    }
                    publish_note.set(String::new());
                    revision += 1;
                }
                Err(failure) => errors.set(failure.errors.into_iter().collect()),
            }
            processing.set(false);
        });
    };

    let reject = move |event: FormEvent| {
        event.prevent_default();
        if processing() {
            return;
        }
        processing.set(true);
        errors.set(BTreeMap::new());
        let body = json!({ "note": reject_note() });
        spawn(async move {
            match api::post::<MutationResponse, _>(&format!("/api/admin/news/{article}/reject"), &body).await {
                Ok(response) => {
                    if let Some(status) = response.status {
                        state.flash.set(Some(status));
                    }
                    reject_note.set(String::new());
                    revision += 1;
                }
                Err(failure) => errors.set(failure.errors.into_iter().collect()),
            }
            processing.set(false);
        });
    };

    match snapshot {
        None => rsx! {
            document::Title { "Revisão de notícia · Ziken" }
            PageSkeleton {}
        },
        Some(Err(error)) => rsx! {
            document::Title { "Revisão de notícia · Ziken" }
            ErrorState {
                status: (error.status != 0).then_some(error.status),
                title: if error.is_not_found() { "Notícia não encontrada".to_string() } else { "Não foi possível carregar a notícia".to_string() },
                description: Some(error.message),
            }
        },
        Some(Ok(data)) => {
            let article_data = data.article;
            let content = article_data
                .content
                .clone()
                .or_else(|| article_data.summary.clone())
                .unwrap_or_else(|| "Sem conteúdo.".to_string());
            let title = format!("{} · Moderação", article_data.title);
            let status_message = (state.flash)();
            let summary = plain_text(article_data.summary.as_deref());

            rsx! {
                document::Title { "{title}" }
                PokedexPage {
                    title: "REVISÃO DE NOTÍCIA".to_string(),
                    kicker: "MODERAÇÃO · FONTE E HISTÓRICO".to_string(),
                    meta: Some("ADMIN".to_string()),
                    PokedexBack { href: "/admin/noticias".to_string(), "Voltar ao livro de registro" }

                    div { class: "mt-4",
                        StatusBanner { message: status_message }
                    }

                    div { class: "mt-5 grid grid-cols-1 gap-7 lg:grid-cols-[minmax(0,1fr)_20rem]",
                        article { class: "paper-sheet p-5 sm:p-7",
                            p { class: "dex-meta",
                                {article_data.status.clone()}
                                " · "
                                {data.source.name.clone()}
                                " · "
                                {format_date(&article_data.published_at).unwrap_or_default()}
                                if let Some(author) = article_data.author.clone() {
                                    " · {author}"
                                }
                            }
                            h1 { class: "dex-section-title mt-2 text-4xl leading-[0.95] sm:text-5xl", {article_data.title.clone()} }
                            a {
                                href: "{article_data.url}",
                                target: "_blank",
                                rel: "noreferrer",
                                class: "link mt-2 inline-block text-sm font-semibold",
                                "Abrir matéria original"
                            }
                            if let Some(image) = article_data.image_url.clone() {
                                img { src: "{image}", alt: "", class: "mt-5 max-h-80 w-full border border-ink/20 object-cover grayscale-[15%]" }
                            }
                            if let Some(summary) = summary.clone() {
                                p { class: "mt-5 dex-section-title text-xl leading-8 text-ink-soft", {summary} }
                            }
                            div { class: "article-body mt-5", dangerous_inner_html: "{content}" }
                            p { class: "note mt-4 text-xs",
                                "Conteúdo sanitizado na ingestão. A fonte original é sempre linkada acima."
                            }
                        }

                        aside {
                            if article_data.status == "draft" {
                                div { class: "space-y-4",
                                    form { onsubmit: publish, class: "paper-sheet p-4",
                                        h2 { class: "dex-section-title text-2xl leading-none", "Publicar" }
                                        p { class: "mt-1 text-xs text-ink-soft", "A matéria passa a aparecer no portal público." }
                                        label { r#for: "publish-note", class: "dex-meta", "Nota de revisão (opcional)" }
                                        Textarea {
                                            id: "publish-note".to_string(),
                                            rows: "2".to_string(),
                                            class: "mt-1",
                                            value: "{publish_note}",
                                            oninput: move |value| publish_note.set(value),
                                        }
                                        if let Some(error) = errors().get("note") {
                                            p { class: "mt-1 text-xs text-margin", role: "alert", {error.clone()} }
                                        }
                                        Button { kind: ButtonKind::Primary, button_type: "submit".to_string(), class: "mt-2 w-full", disabled: processing(), "Publicar notícia" }
                                    }

                                    form { onsubmit: reject, class: "paper-sheet p-4",
                                        h2 { class: "dex-section-title text-2xl leading-none text-margin", "Rejeitar" }
                                        p { class: "mt-1 text-xs text-ink-soft", "A matéria não será publicada. Explique o motivo." }
                                        label { r#for: "reject-note", class: "dex-meta", "Motivo da rejeição" }
                                        Textarea {
                                            id: "reject-note".to_string(),
                                            rows: "2".to_string(),
                                            required: true,
                                            class: "mt-1",
                                            value: "{reject_note}",
                                            oninput: move |value| reject_note.set(value),
                                        }
                                        if let Some(error) = errors().get("note") {
                                            p { class: "mt-1 text-xs text-margin", role: "alert", {error.clone()} }
                                        }
                                        Button { kind: ButtonKind::Danger, button_type: "submit".to_string(), class: "mt-2 w-full", disabled: processing(), "Rejeitar notícia" }
                                    }
                                }
                            }

                            section { class: "mt-6",
                                h2 { class: "dex-section-title text-2xl leading-none", "Histórico de revisão" }
                                if !data.reviews.is_empty() {
                                    div { class: "mt-2 border-t border-rule",
                                        for (index, review) in data.reviews.iter().enumerate() {
                                            div { key: "{index}", class: "border-b border-rule py-2 text-sm",
                                                p { class: "dex-meta",
                                                    {review.decision.clone()}
                                                    " · {review.reviewer_name} · "
                                                    {format_date(&review.created_at).unwrap_or_default()}
                                                }
                                                if let Some(note) = review.note.clone() {
                                                    p { class: "mt-1 text-ink-soft", {note} }
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    p { class: "mt-2 text-sm text-ink-faint", "Nenhuma revisão registrada." }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
