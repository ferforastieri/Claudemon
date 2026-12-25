#[cfg(not(target_os = "android"))]
use base64::Engine;
#[cfg(not(target_os = "android"))]
use base64::engine::general_purpose::STANDARD as BASE64;
use dioxus::prelude::*;

use crate::api;
use crate::format::format_date;
use crate::types::{
    CardGradingData, GameGradingData, GradingBlackAndWhite, GradingFactor, GradingFlaw, GradingReportView,
};

#[component]
pub fn PhotoPicker(
    label: String,
    #[props(default)] disabled: bool,
    #[props(default)] compact: bool,
    on_pick: EventHandler<String>,
    on_error: EventHandler<String>,
    #[props(default)] on_native_request: EventHandler<()>,
) -> Element {
    let _ = on_native_request;
    let class = if compact {
        "grading-pick grading-pick-compact"
    } else {
        "grading-pick"
    };

    #[cfg(target_os = "android")]
    {
        let click = move |_| {
            if disabled {
                return;
            }
            on_native_request.call(());
            if let Err(error) = crate::android_picker::request_pick() {
                on_error.call(error);
            }
        };
        return rsx! {
            button {
                r#type: "button",
                class: "{class}",
                disabled,
                onclick: click,
                span { class: "grading-pick-icon", aria_hidden: "true", "▣" }
                span { {label} }
            }
        };
    }

    #[cfg(not(target_os = "android"))]
    {
        let change = move |event: FormEvent| {
            let Some(file) = event.files().into_iter().next() else {
                return;
            };
            if file.size() > 6 * 1024 * 1024 {
                on_error.call("A imagem pode ter no máximo 6 MB.".to_string());
                return;
            }
            spawn(async move {
                match file.read_bytes().await {
                    Ok(bytes) => {
                        if bytes.is_empty() {
                            on_error.call("A imagem está vazia.".to_string());
                            return;
                        }
                        let mime = file.content_type().unwrap_or_else(|| "image/jpeg".to_string());
                        let data_url = format!("data:{mime};base64,{}", BASE64.encode(&bytes));
                        on_pick.call(data_url);
                    }
                    Err(_) => on_error.call("Não foi possível ler a imagem escolhida.".to_string()),
                }
            });
        };
        return rsx! {
            label { class: "{class}",
                input {
                    r#type: "file",
                    accept: "image/*",
                    class: "grading-pick-input",
                    disabled,
                    onchange: change,
                }
                span { class: "grading-pick-icon", aria_hidden: "true", "▣" }
                span { {label} }
            }
        };
    }
}

#[component]
pub fn GradingSlab(
    grade: u8,
    title: String,
    kind: String,
    code: String,
    #[props(default)] front_image: Option<String>,
) -> Element {
    let mut rotation = use_signal(|| (0_i32, 0_i32));
    let mut drag_start = use_signal(|| None::<(f64, f64, i32, i32)>);
    let (rot_x, rot_y) = rotation();
    let transform = format!("rotateX({rot_x}deg) rotateY({rot_y}deg)");
    let is_card = kind == "card";
    let grade_label = format!("ZKN {grade}");
    let short_code = code
        .chars()
        .rev()
        .take(8)
        .collect::<String>()
        .chars()
        .rev()
        .collect::<String>();

    let down = move |event: PointerEvent| {
        let point = event.client_coordinates();
        let current = rotation();
        drag_start.set(Some((point.x, point.y, current.0, current.1)));
    };
    let move_drag = move |event: PointerEvent| {
        let Some((start_x, start_y, start_rot_x, start_rot_y)) = drag_start() else {
            return;
        };
        let point = event.client_coordinates();
        let dx = point.x - start_x;
        let dy = point.y - start_y;
        let next_x = (start_rot_x as f64 - dy * 0.35).clamp(-70.0, 70.0) as i32;
        let next_y = (start_rot_y as f64 + dx * 0.55) as i32;
        rotation.set((next_x, next_y));
    };
    let stop_drag = move |_| drag_start.set(None);
    let turn_left = move |_| rotation.set((rotation().0, rotation().1 - 35));
    let turn_right = move |_| rotation.set((rotation().0, rotation().1 + 35));
    let reset = move |_| rotation.set((0, 0));

    rsx! {
        div { class: "grading-slab-wrap",
            div {
                class: "grading-slab-scene",
                role: "img",
                aria_label: "Slab virtual Ziken Grade {grade_label} para {title}",
                onpointerdown: down,
                onpointermove: move_drag,
                onpointerup: stop_drag,
                onpointercancel: stop_drag,
                onpointerleave: stop_drag,
                div { class: "grading-slab", style: "transform: {transform}",
                    div { class: "grading-slab-face grading-slab-front",
                        div { class: "grading-slab-topline",
                            span { class: "grading-slab-brand", "ZIKEN GRADE" }
                            span { class: "grading-slab-grade", "{grade_label}" }
                        }
                        div { class: "grading-slab-window",
                            if let Some(image) = front_image.filter(|_| is_card) {
                                img { src: "{image}", alt: "Carta avaliada no slab virtual", class: "grading-slab-card" }
                            } else {
                                div { class: "grading-slab-emblem",
                                    span { class: "grading-slab-emblem-mark", "Z" }
                                    span { class: "grading-slab-emblem-sub", if is_card { "CARTA" } else { "POKÉMON DE VIDEOGAME" } }
                                }
                            }
                        }
                        div { class: "grading-slab-caption",
                            span { class: "grading-slab-title", {title.clone()} }
                            span { class: "grading-slab-virtual", "LAUDO VIRTUAL · NÃO OFICIAL" }
                        }
                    }
                    div { class: "grading-slab-edge grading-slab-edge-top" }
                    div { class: "grading-slab-edge grading-slab-edge-bottom" }
                    div { class: "grading-slab-edge grading-slab-edge-left" }
                    div { class: "grading-slab-edge grading-slab-edge-right" }
                    div { class: "grading-slab-face grading-slab-back",
                        div { class: "grading-slab-back-brand", "ZIKEN GRADE" }
                        div { class: "grading-slab-back-code", "{short_code}" }
                        p { "Certificado digital de laudo virtual. Confira o código no link público." }
                        p { "Não é certificação oficial PSA, TAG ou similar." }
                    }
                }
            }
            div { class: "grading-slab-controls",
                button { r#type: "button", class: "grading-slab-btn", onclick: turn_left, aria_label: "Girar slab para a esquerda", "← Girar" }
                button { r#type: "button", class: "grading-slab-btn", onclick: reset, "Centralizar" }
                button { r#type: "button", class: "grading-slab-btn", onclick: turn_right, aria_label: "Girar slab para a direita", "Girar →" }
            }
            p { class: "grading-slab-hint", "Arraste o slab ou use os botões para girar." }
        }
    }
}

fn score_label(value: u8) -> String {
    format!("ZKN {value}")
}

fn severity_class(severity: &str) -> &'static str {
    match severity {
        "grave" => "grading-badge grading-badge-danger",
        "moderada" => "grading-badge grading-badge-warn",
        _ => "grading-badge grading-badge-soft",
    }
}

fn impact_class(impact: &str) -> &'static str {
    match impact {
        "aumenta" => "grading-badge grading-badge-up",
        "reduz" => "grading-badge grading-badge-danger",
        _ => "grading-badge grading-badge-soft",
    }
}

fn confidence_label(value: &str) -> &'static str {
    match value {
        "alta" => "Confiança alta",
        "media" => "Confiança média",
        _ => "Confiança baixa",
    }
}

#[component]
fn ScoreBar(label: String, value: u8) -> Element {
    let width = format!("{}%", u32::from(value.min(10)) * 10);
    rsx! {
        div { class: "grading-score-row",
            span { class: "grading-score-name", {label} }
            span { class: "grading-score-track", aria_hidden: "true",
                span { class: "grading-score-fill", style: "width: {width};" }
            }
            b { class: "grading-score-value", {score_label(value)} }
        }
    }
}

#[component]
fn BlackAndWhiteBlock(data: GradingBlackAndWhite) -> Element {
    rsx! {
        section { class: "grading-subsection grading-bw",
            h3 { "Inspeção em preto e branco" }
            p { class: "grading-bw-summary", {data.summary} }
            div { class: "grading-bw-grid",
                div { b { "Bordas" } p { {data.edges} } }
                div { b { "Cantos" } p { {data.corners} } }
                div { b { "Superfície" } p { {data.surface} } }
            }
        }
    }
}

#[component]
fn FlawList(flaws: Vec<GradingFlaw>) -> Element {
    if flaws.is_empty() {
        return rsx! {
            p { class: "grading-muted", "Nenhuma falha localizada foi apontada no laudo." }
        };
    }
    rsx! {
        ul { class: "grading-list",
            for (index, flaw) in flaws.iter().enumerate() {
                li { key: "{index}", class: "grading-list-item",
                    div { class: "grading-list-head",
                        span { class: "grading-list-title", {flaw.location.clone()} }
                        span { class: severity_class(&flaw.severity), {flaw.severity.clone()} }
                    }
                    p { {flaw.description.clone()} }
                }
            }
        }
    }
}

#[component]
fn FactorList(factors: Vec<GradingFactor>) -> Element {
    if factors.is_empty() {
        return rsx! {
            p { class: "grading-muted", "Nenhum fator de raridade foi detalhado pela IA; veja as ressalvas do laudo." }
        };
    }
    rsx! {
        ul { class: "grading-list",
            for (index, factor) in factors.iter().enumerate() {
                li { key: "{index}", class: "grading-list-item",
                    div { class: "grading-list-head",
                        span { class: "grading-list-title", {factor.factor.clone()} }
                        span { class: impact_class(&factor.impact), {factor.impact.clone()} }
                    }
                    p { {factor.explanation.clone()} }
                }
            }
        }
    }
}

#[component]
fn LimitationsList(items: Vec<String>) -> Element {
    if items.is_empty() {
        return rsx! {};
    }
    rsx! {
        section { class: "grading-subsection",
            h3 { "Ressalvas e limites" }
            ul { class: "grading-limitations",
                for (index, item) in items.iter().enumerate() {
                    li { key: "{index}", {item.clone()} }
                }
            }
        }
    }
}

#[component]
fn CardReportDetails(data: CardGradingData) -> Element {
    let identification = data.identification;
    rsx! {
        section { class: "grading-subsection",
            h3 { "Carta identificada" }
            dl { class: "grading-facts",
                div { dt { "Nome" } dd { {identification.name.clone()} } }
                if !identification.set_name.is_empty() {
                    div { dt { "Coleção" } dd { {identification.set_name.clone()} } }
                }
                if !identification.number.is_empty() {
                    div { dt { "Número" } dd { {identification.number.clone()} } }
                }
                if !identification.language.is_empty() {
                    div { dt { "Idioma" } dd { {identification.language.clone()} } }
                }
                if !identification.rarity.is_empty() {
                    div { dt { "Raridade" } dd { {identification.rarity.clone()} } }
                }
                div { dt { "Lados avaliados" } dd { {format!("{} de 4", data.extra_count)} } }
            }
            if !identification.notes.is_empty() {
                p { class: "grading-muted", {identification.notes.clone()} }
            }
        }
        section { class: "grading-subsection",
            h3 { "Notas por critério" }
            div { class: "grading-scores",
                ScoreBar { label: "Centralização".to_string(), value: data.subscores.centering }
                ScoreBar { label: "Cantos".to_string(), value: data.subscores.corners }
                ScoreBar { label: "Bordas".to_string(), value: data.subscores.edges }
                ScoreBar { label: "Superfície".to_string(), value: data.subscores.surface }
            }
        }
        BlackAndWhiteBlock { data: data.black_and_white.clone() }
        section { class: "grading-subsection",
            h3 { "Falhas localizadas" }
            FlawList { flaws: data.flaws.clone() }
        }
        div { class: "grading-confidence",
            span { class: "grading-badge grading-badge-soft", {confidence_label(&data.confidence)} }
        }
    }
}

#[component]
fn GameReportDetails(data: GameGradingData) -> Element {
    rsx! {
        section { class: "grading-subsection",
            h3 { "Dados reconhecidos no print" }
            dl { class: "grading-facts",
                div { dt { "Pokémon" } dd { {data.pokemon.clone()} } }
                div { dt { "Jogo / origem" } dd { {data.game.clone()} } }
                if !data.origin.is_empty() {
                    div { dt { "Origem" } dd { {data.origin.clone()} } }
                }
                if let Some(year) = data.year {
                    div { dt { "Ano" } dd { "{year}" } }
                }
                div { dt { "Shiny" } dd { if data.shiny { "Sim" } else { "Não" } } }
                if !data.event.is_empty() {
                    div { dt { "Evento" } dd { {data.event.clone()} } }
                }
                if !data.ribbon.is_empty() {
                    div { dt { "Ribbon / marca" } dd { {data.ribbon.clone()} } }
                }
                if !data.ball.is_empty() {
                    div { dt { "Bola" } dd { {data.ball.clone()} } }
                }
                if let Some(level) = data.level {
                    div { dt { "Nível" } dd { "{level}" } }
                }
                div { dt { "Prints da tela de summary" } dd { if data.has_photo { "Enviados" } else { "Não enviados" } } }
            }
            if !data.notes.is_empty() {
                p { class: "grading-muted", {data.notes.clone()} }
            }
        }
        section { class: "grading-subsection",
            h3 { "Raridade" }
            div { class: "grading-tier-row",
                span { class: "grading-tier", {data.tier.clone()} }
                span { class: "grading-badge grading-badge-soft", {confidence_label(&data.confidence)} }
            }
            FactorList { factors: data.rarity_factors.clone() }
        }
    }
}

#[component]
pub fn GradingReportDetails(report: GradingReportView) -> Element {
    let created = format_date(&report.created_at).unwrap_or_else(|| report.created_at.clone());
    let kind_label = if report.kind == "card" { "Carta" } else { "Jogo" };
    rsx! {
        div { class: "grading-report-meta",
            span { class: "grading-badge grading-badge-soft", {kind_label} }
            span { class: "grading-muted", "Emitido em {created}" }
        }
        p { class: "grading-summary", {report.summary.clone()} }
        if let Some(card) = report.card.clone() {
            CardReportDetails { data: card.clone() }
        }
        if let Some(game) = report.game.clone() {
            GameReportDetails { data: game.clone() }
        }
        {match &report.game {
            Some(game) => rsx! {
                p { class: "grading-legitimacy", {game.legitimacy_note.clone()} }
                LimitationsList { items: game.limitations.clone() }
            },
            None => rsx! {
                LimitationsList { items: report.card.clone().map(|card| card.limitations).unwrap_or_default() }
            },
        }}
        p { class: "grading-disclaimer", {report.disclaimer.clone()} }
    }
}

#[component]
pub fn GradingPhotoGrid(photos: Vec<(String, String)>) -> Element {
    if photos.is_empty() {
        return rsx! {};
    }
    rsx! {
        section { class: "grading-subsection grading-photos",
            h3 { "Imagens avaliadas" }
            div { class: "grading-photo-grid",
                for (index, (slot, image)) in photos.iter().enumerate() {
                    figure { key: "{index}", class: "grading-photo",
                        img { src: "{image}", alt: "Foto {slot}", loading: "lazy", decoding: "async" }
                        figcaption { {slot.clone()} }
                    }
                }
            }
        }
    }
}

pub fn certificate_absolute_url(report: &GradingReportView) -> String {
    api::public_url(&report.certificate_url)
}

#[component]
pub fn GradingResultPanel(report: GradingReportView, #[props(default)] photos: Vec<(String, String)>) -> Element {
    let cert_url = certificate_absolute_url(&report);
    let front_image = report.card.as_ref().and_then(|_| {
        photos
            .iter()
            .find(|(slot, _)| slot.eq_ignore_ascii_case("frente"))
            .map(|(_, image)| image.clone())
    });
    rsx! {
        div { class: "grading-result",
            div { class: "grading-result-hero",
                GradingSlab {
                    grade: report.grade,
                    title: report.title.clone(),
                    kind: report.kind.clone(),
                    code: report.certificate_code.clone(),
                    front_image,
                }
                div { class: "grading-result-head",
                    p { class: "dex-page-kicker", "LAUDO ZIKEN GRADE · VIRTUAL" }
                    div { class: "grading-grade-row",
                        span { class: "grading-grade-mark", {report.grade_label.clone()} }
                        span { class: "grading-badge grading-badge-soft", "Escala ZKN 0 a 10" }
                    }
                    h2 { class: "grading-result-title", {report.title.clone()} }
                    p { class: "grading-muted", "Código do certificado: " code { {report.certificate_code.clone()} } }
                    p { class: "grading-muted grading-hash", "Hash de integridade: " code { {report.integrity_hash.clone()} } }
                    div { class: "grading-cert-actions",
                        a { class: "os-primary-btn grading-cert-link", href: "{cert_url}", target: "_blank", rel: "noopener",
                            "Abrir certificado público"
                        }
                        span { class: "grading-muted", "Link público não listado; não mostra fotos nem dados da conta." }
                    }
                }
            }
            GradingPhotoGrid { photos }
            GradingReportDetails { report: report.clone() }
        }
    }
}

#[component]
pub fn CertificatePanel(report: GradingReportView) -> Element {
    let created = format_date(&report.created_at).unwrap_or_else(|| report.created_at.clone());
    let kind_label = if report.kind == "card" {
        "Carta Pokémon TCG"
    } else {
        "Pokémon de videogame"
    };
    rsx! {
        div { class: "grading-certificate",
            div { class: "grading-certificate-head",
                img { src: asset!("/assets/brand/ziken-tvcg.png"), alt: "Ziken TVCG", class: "grading-cert-logo" }
                span { class: "grading-badge grading-badge-soft", "CERTIFICADO DIGITAL · LAUDO VIRTUAL" }
            }
            div { class: "grading-certificate-hero",
                GradingSlab {
                    grade: report.grade,
                    title: report.title.clone(),
                    kind: report.kind.clone(),
                    code: report.certificate_code.clone(),
                }
                div { class: "grading-certificate-copy",
                    p { class: "dex-page-kicker", "ZIKEN GRADE · {kind_label}" }
                    div { class: "grading-grade-row",
                        span { class: "grading-grade-mark", {report.grade_label.clone()} }
                        span { class: "grading-badge grading-badge-soft", "Escala ZKN 0 a 10" }
                    }
                    h2 { {report.title.clone()} }
                    dl { class: "grading-facts",
                        div { dt { "Código" } dd { code { {report.certificate_code.clone()} } } }
                        div { dt { "Emitido em" } dd { "{created}" } }
                        div { dt { "Hash de integridade" } dd { code { class: "grading-hash", {report.integrity_hash.clone()} } } }
                    }
                    p { class: "grading-muted", "Este link é público e não listado. Ele não exibe fotos nem dados da conta de quem pediu o laudo." }
                }
            }
            GradingReportDetails { report: report.clone() }
        }
    }
}
