use dioxus::prelude::*;

use crate::Route;
use crate::components::chrome::{PokedexMenuButton, PokedexPage};
use crate::format::type_label;

#[component]
pub fn TypeBadge(kind: String) -> Element {
    let class = format!("dex-type dex-type-{}", kind.to_lowercase());
    rsx! {
        span { class, {type_label(&kind)} }
    }
}

#[component]
pub fn StatusBanner(message: Option<String>) -> Element {
    let Some(message) = message else {
        return rsx! {};
    };

    rsx! {
        p { role: "status", class: "note mb-5 border-ink/30 bg-torchic-soft/40 text-ink", {message} }
    }
}

#[component]
pub fn EmptyState(
    title: String,
    #[props(default)] description: Option<String>,
    #[props(default)] action: Option<Element>,
) -> Element {
    rsx! {
        div { role: "status", class: "dex-empty-box",
            p { class: "dex-empty-box-title", {title.to_uppercase()} }
            if let Some(description) = description {
                p { {description} }
            }
            if let Some(action) = action {
                div { class: "dex-inline", style: "margin-top: 9px", {action} }
            }
        }
    }
}

#[component]
pub fn ErrorState(
    #[props(default)] status: Option<u16>,
    title: String,
    #[props(default)] description: Option<String>,
) -> Element {
    let code = status.unwrap_or(404);
    rsx! {
        div { class: "dex-content-scroll",
            div { class: "dex-page",
                div { class: "dex-panel", style: "margin-top: 24px",
                    div { class: "dex-spread", style: "margin-bottom: 10px",
                        PokedexMenuButton {}
                        span { class: "dex-meta", "ARQUIVO · ERRO" }
                    }
                    div { class: "dex-hero-line",
                        span { class: "dex-title-plaque", "{code}" }
                        div {
                            h1 { class: "dex-section-title", style: "font-size: 18px", {title} }
                            if let Some(description) = description {
                                p { class: "dex-section-sub", {description} }
                            }
                        }
                    }
                    div { class: "dex-inline", style: "margin-top: 14px",
                        Link { to: "/", class: "dex-btn dex-btn-a",
                            span { class: "dex-face", "A" }
                            "VOLTAR AO INÍCIO"
                        }
                        Link { to: "/pokedex", class: "dex-btn", "ABRIR POKÉDEX" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn PageSkeleton() -> Element {
    rsx! {
        div {
            class: "mx-auto w-full max-w-[78rem] flex-1 px-4 py-8 sm:px-6 lg:px-8",
            aria_busy: "true",
            aria_label: "Carregando conteúdo",
            div { class: "animate-pulse bg-paper-deep h-3 w-28" }
            div { class: "animate-pulse bg-paper-deep mt-3 h-12 w-96 max-w-full" }
            div { class: "animate-pulse bg-paper-deep mt-6 h-10 w-full" }
            div { class: "mt-6 grid gap-3 sm:grid-cols-2",
                for index in 0..8 {
                    div { key: "{index}", class: "animate-pulse bg-paper-deep h-16" }
                }
            }
        }
    }
}

#[component]
pub fn FormField(
    label: String,
    value: String,
    oninput: EventHandler<String>,
    #[props(default)] input_type: String,
    #[props(default)] name: String,
    #[props(default)] error: Option<String>,
    #[props(default)] hint: Option<String>,
    #[props(default)] placeholder: String,
    #[props(default)] autocomplete: String,
    #[props(default)] required: bool,
    #[props(default)] readonly: bool,
) -> Element {
    let id = if name.is_empty() {
        format!("field-{}", label.to_lowercase().replace(' ', "-"))
    } else {
        name.clone()
    };
    let input_type = if input_type.is_empty() {
        "text".to_string()
    } else {
        input_type
    };
    let error_id = format!("{id}-error");
    let has_error = error.is_some();

    rsx! {
        label { class: "block", r#for: "{id}",
            span { class: "t-label text-[0.6rem]", {label} }
            input {
                id: "{id}",
                class: "field mt-1",
                r#type: "{input_type}",
                name: "{name}",
                value: "{value}",
                placeholder: "{placeholder}",
                autocomplete: "{autocomplete}",
                required,
                readonly,
                aria_invalid: has_error.then_some("true"),
                aria_describedby: if has_error { Some(error_id.clone()) } else { None },
                oninput: move |event| oninput.call(event.value()),
            }
            if let Some(hint) = hint.filter(|_| error.is_none()) {
                span { class: "dex-field-hint mt-1 block", {hint} }
            }
            if let Some(error) = error {
                span { id: "{error_id}", role: "alert", class: "dex-error mt-1 block", {error} }
            }
        }
    }
}

#[component]
pub fn AuthPanel(
    title: String,
    #[props(default)] subtitle: Option<String>,
    #[props(default)] footer: Option<Element>,
    children: Element,
) -> Element {
    rsx! {
        main { class: "dex-auth-wrap",
            div { class: "dex-auth",
                div { class: "dex-panel",
                    div { class: "dex-spread", style: "margin-bottom: 6px",
                        PokedexMenuButton {}
                        span { class: "dex-meta", "FICHA DO TREINADOR · ACESSO" }
                    }
                    h1 { class: "dex-auth-title", style: "margin-top: 4px", {title} }
                    if let Some(subtitle) = subtitle {
                        p { class: "dex-auth-sub", {subtitle} }
                    }
                    div { class: "dex-auth-body", {children} }
                }
                if let Some(footer) = footer {
                    div { class: "dex-auth-footer", {footer} }
                }
            }
        }
    }
}

#[component]
pub fn LegalPage(title: String, updated_at: String, children: Element) -> Element {
    let route = use_route::<Route>();
    let active = match route {
        Route::Privacy {} => "/privacidade",
        Route::Terms {} => "/termos",
        Route::Cookies {} => "/cookies",
        Route::LegalContact {} => "/contato",
        _ => "",
    };
    let docs = [
        ("/privacidade", "Privacidade"),
        ("/termos", "Termos"),
        ("/cookies", "Cookies"),
        ("/contato", "Contato"),
    ];
    let kicker = format!("LEGAL · ATUALIZADO EM {updated_at}");
    let updated_label = format!("CLAUDEMON · ATUALIZADO EM {updated_at}");

    rsx! {
        PokedexPage { title: "DOCUMENTOS".to_string(), kicker, meta: Some("CLAUDEMON".to_string()),
            div { class: "dex-legal-layout",
                aside { class: "dex-legal-nav",
                    p { class: "dex-meta", "DOCUMENTO" }
                    nav { aria_label: "Documentos legais", style: "margin-top: 6px",
                        for (href, label) in docs {
                            Link {
                                key: "{href}",
                                to: href,
                                aria_current: (active == href).then_some("page"),
                                if active == href { "▶ " }
                                {label}
                            }
                        }
                    }
                }
                article { class: "dex-panel",
                    h1 { class: "dex-section-title", style: "font-size: 18px", {title} }
                    p { class: "dex-meta", style: "margin-top: 4px", "{updated_label}" }
                    div { class: "dex-prose", style: "margin-top: 12px", {children} }
                }
            }
        }
    }
}

#[component]
pub fn FormErrorSummary(errors: Vec<String>) -> Element {
    if errors.is_empty() {
        return rsx! {};
    }

    rsx! {
        p { role: "alert", class: "note mt-4 border-margin bg-margin/5 text-sm dex-error",
            "Revise os campos destacados antes de salvar."
        }
    }
}
