use dioxus::prelude::*;

use crate::components::icons::MenuIcon;
use crate::components::layout::use_pokedex_layout;
use crate::format::type_label;

pub const FAN_NOTICE: &str =
    "Projeto de fã independente, sem vínculo com Nintendo, The Pokémon Company, Creatures Inc. ou Game Freak.";

pub const LEGAL_LINKS: [(&str, &str); 4] = [
    ("/privacidade", "Privacidade"),
    ("/termos", "Termos"),
    ("/cookies", "Cookies"),
    ("/contato", "Contato"),
];

#[component]
pub fn PokedexMenuButton() -> Element {
    let layout = use_pokedex_layout();
    let expanded = layout.menu_expanded();
    rsx! {
        button {
            r#type: "button",
            class: "dex-header-menu",
            onclick: move |_| layout.open_sidebar.call(()),
            aria_controls: "dex-menu",
            aria_expanded: if expanded { "true" } else { "false" },
            aria_label: "Abrir menu",
            MenuIcon {}
            span { "MENU" }
        }
    }
}

#[component]
pub fn PokedexPageHead(
    title: String,
    kicker: String,
    #[props(default)] meta: Option<String>,
    #[props(default)] head: Option<Element>,
) -> Element {
    rsx! {
        header { class: "dex-page-head",
            div { class: "dex-page-head-row",
                PokedexMenuButton {}
                div { class: "dex-page-title",
                    h1 { class: "dex-title-plaque", {title} }
                    p { class: "dex-page-kicker", {kicker} }
                }
                if let Some(meta) = meta {
                    p { class: "dex-page-meta", {meta} }
                }
            }
            if let Some(head) = head {
                {head}
            }
        }
    }
}

#[component]
pub fn PokedexPage(
    title: String,
    kicker: String,
    #[props(default)] meta: Option<String>,
    #[props(default = true)] legal: bool,
    #[props(default)] head: Option<Element>,
    children: Element,
) -> Element {
    rsx! {
        div { class: "dex-content-scroll",
            div { class: "dex-page",
                PokedexPageHead { title, kicker, meta, head }
                {children}
                if legal {
                    PokedexLegalStrip {}
                }
            }
        }
    }
}

#[component]
pub fn PokedexBack(href: String, children: Element) -> Element {
    rsx! {
        Link { to: href, class: "dex-back", "← " {children} }
    }
}

#[component]
pub fn PokedexLegalStrip() -> Element {
    rsx! {
        footer { class: "dex-legal-strip",
            p { {FAN_NOTICE} }
            nav { aria_label: "Links legais",
                for (href, label) in LEGAL_LINKS {
                    Link { key: "{href}", to: href, {label} }
                }
            }
        }
    }
}

#[component]
pub fn PokedexTypes(types: Vec<String>, #[props(default)] class: String) -> Element {
    let class_name = format!("dex-types {class}");
    rsx! {
        span { class: class_name,
            for kind in types.iter() {
                span { key: "{kind}", class: "dex-type dex-type-{kind.to_lowercase()}", {type_label(kind)} }
            }
        }
    }
}
