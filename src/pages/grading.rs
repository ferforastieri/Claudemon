use dioxus::prelude::*;
use serde_json::json;

use crate::api;
use crate::components::{
    Button, ButtonKind, CertificatePanel, EmptyState, ErrorState, GradingResultPanel, PageSkeleton, PhotoPicker,
    PokedexPage,
};
use crate::format::format_date;
use crate::types::{
    CardIdentification, GradingCertificateResponse, GradingHistoryData, GradingIdentifyResponse, GradingReportResponse,
    GradingReportSummary, GradingReportView,
};

const SIDE_SLOTS: [&str; 4] = ["Lado superior", "Lado inferior", "Lado esquerdo", "Lado direito"];

#[derive(Clone, Copy, PartialEq)]
enum PickTarget {
    Initial,
    Back,
    Side(usize),
    Screenshot,
}

fn error_text(error: &api::ApiError) -> String {
    if error.errors.is_empty() {
        return error.message.clone();
    }
    let details = error.errors.values().cloned().collect::<Vec<_>>().join(" ");
    format!("{} {}", error.message, details).trim().to_string()
}

fn short_summary(text: &str) -> String {
    let compact = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if compact.chars().count() > 140 {
        let mut short = compact.chars().take(140).collect::<String>();
        short.push('…');
        short
    } else {
        compact
    }
}

fn pick_label(filled: bool) -> String {
    if filled {
        "Trocar foto".to_string()
    } else {
        "Enviar foto".to_string()
    }
}

#[component]
pub fn GradingPage() -> Element {
    let resource = use_resource(|| async move { api::get::<GradingHistoryData>("/api/grading").await });
    let snapshot = resource.read().clone();

    match snapshot {
        None => rsx! {
            document::Title { "Avaliação · Ziken" }
            PageSkeleton {}
        },
        Some(Err(error)) if error.is_unauthorized() => rsx! {
            document::Title { "Avaliação · Ziken" }
            PokedexPage { title: "Avaliação".to_string(), kicker: "ZIKEN GRADE · LAUDO VIRTUAL".to_string(),
                div { class: "dex-panel grading-gate",
                    p { class: "dex-page-kicker", "ESCALA ZKN 0 A ZKN 10" }
                    h2 { class: "grading-gate-title", "Entre para avaliar" }
                    p {
                        "O Ziken Grade avalia cartas e Pokémon de videogame a partir de fotos e prints. Envie as fotos obrigatórias de uma carta ou um print da tela de summary de um Pokémon, sem preencher dados à mão. Entre na sua conta para salvar o laudo e gerar o certificado digital com link público não listado."
                    }
                    div { class: "dex-inline grading-gate-actions",
                        Link { to: "/login", class: "os-primary-btn", "Entrar" }
                        Link { to: "/register", class: "dex-btn", "Criar conta" }
                    }
                }
            }
        },
        Some(Err(error)) => rsx! {
            document::Title { "Avaliação · Ziken" }
            ErrorState {
                status: (error.status != 0).then_some(error.status),
                title: "Não foi possível abrir a avaliação".to_string(),
                description: Some(error.message),
            }
        },
        Some(Ok(data)) => rsx! {
            document::Title { "Avaliação · Ziken" }
            PokedexPage {
                title: "Avaliação".to_string(),
                kicker: "ZIKEN GRADE · CARTAS E POKÉMON DE VIDEOGAME".to_string(),
                meta: Some("ESCALA ZKN 0 A ZKN 10".to_string()),
                p { class: "grading-intro",
                    "Envie as fotos de uma carta (frente, verso e 4 lados) ou o print da tela de summary de um Pokémon de videogame. O Ziken reconhece o tipo e a carta automaticamente, sem campos para preencher. Cada laudo recebe nota ZKN 0 a ZKN 10 e gera um certificado digital com link público não listado. Laudo virtual, não é certificação oficial PSA, TAG ou similar."
                }
                GradingWorkspace { initial_reports: data.reports.clone() }
            }
        },
    }
}

#[component]
fn GradingWorkspace(initial_reports: Vec<GradingReportSummary>) -> Element {
    let mut view = use_signal(|| "send".to_string());
    let mut reports = use_signal(|| initial_reports);
    let mut result = use_signal(|| None::<GradingReportView>);
    let mut result_photos = use_signal(Vec::<(String, String)>::new);
    let mut detail_loading = use_signal(|| false);
    let mut detail_error = use_signal(|| None::<String>);

    let on_saved = EventHandler::new(move |(report, photos): (GradingReportView, Vec<(String, String)>)| {
        result_photos.set(photos);
        result.set(Some(report));
        detail_error.set(None);
        spawn(async move {
            if let Ok(data) = api::get::<GradingHistoryData>("/api/grading").await {
                reports.set(data.reports);
            }
        });
    });

    let open_report = EventHandler::new(move |id: i64| {
        detail_loading.set(true);
        detail_error.set(None);
        spawn(async move {
            match api::get::<GradingReportResponse>(&format!("/api/grading/{id}")).await {
                Ok(response) => {
                    result_photos.set(Vec::new());
                    result.set(Some(response.report));
                }
                Err(failure) => detail_error.set(Some(error_text(&failure))),
            }
            detail_loading.set(false);
        });
    });

    let select_send = EventHandler::new(move |_: ()| {
        view.set("send".to_string());
        result.set(None);
        result_photos.set(Vec::new());
        detail_error.set(None);
    });

    let select_history = EventHandler::new(move |_: ()| {
        view.set("history".to_string());
        result.set(None);
        result_photos.set(Vec::new());
        detail_error.set(None);
    });

    let reports_snapshot = reports();
    let active_view = view();
    let current_result = result();

    rsx! {
        if let Some(report) = current_result {
            div { class: "grading-result-actions",
                Button { kind: ButtonKind::Primary, onclick: move |_| select_send.call(()), "Novo envio" }
                Button {
                    kind: ButtonKind::Secondary,
                    onclick: move |_| select_history.call(()),
                    {format!("Meus laudos ({})", reports_snapshot.len())}
                }
            }
            GradingResultPanel { report: report.clone(), photos: result_photos() }
        } else {
            nav { class: "grading-tabs", aria_label: "Navegação da avaliação",
                button {
                    r#type: "button",
                    class: if active_view == "send" { "grading-tab is-active" } else { "grading-tab" },
                    aria_current: (active_view == "send").then_some("page"),
                    onclick: move |_| select_send.call(()),
                    "Enviar fotos"
                }
                button {
                    r#type: "button",
                    class: if active_view == "history" { "grading-tab is-active" } else { "grading-tab" },
                    aria_current: (active_view == "history").then_some("page"),
                    onclick: move |_| select_history.call(()),
                    {format!("Meus laudos ({})", reports_snapshot.len())}
                }
            }
            if active_view == "history" {
                div { class: "grading-history",
                    if detail_loading() {
                        p { role: "status", class: "grading-muted", "Carregando laudo…" }
                    }
                    if let Some(message) = detail_error() {
                        p { role: "alert", class: "grading-alert", {message} }
                    }
                    if reports_snapshot.is_empty() {
                        EmptyState {
                            title: "Nenhum laudo salvo ainda".to_string(),
                            description: Some("Envie fotos de uma carta ou um print de summary para criar o primeiro laudo Ziken Grade.".to_string()),
                            action: rsx! {
                                Button { kind: ButtonKind::Primary, onclick: move |_| select_send.call(()), "Enviar fotos" }
                            },
                        }
                    } else {
                        div { class: "grading-history-list",
                            for item in reports_snapshot.iter() {
                                button {
                                    key: "{item.id}",
                                    r#type: "button",
                                    class: "grading-history-item",
                                    onclick: {
                                        let id = item.id;
                                        move |_| open_report.call(id)
                                    },
                                    span { class: "grading-history-grade", {item.grade_label.clone()} }
                                    span { class: "grading-history-copy",
                                        b { {item.title.clone()} }
                                        small { {short_summary(&item.summary)} }
                                        small {
                                            if item.kind == "card" { "Carta" } else { "Pokémon de videogame" }
                                            " · "
                                            {format_date(&item.created_at).unwrap_or_else(|| item.created_at.clone())}
                                            " · "
                                            {item.certificate_code.clone()}
                                        }
                                    }
                                    span { class: "grading-history-arrow", aria_hidden: "true", "›" }
                                }
                            }
                        }
                    }
                }
            } else {
                GradingUpload { on_saved }
            }
        }
    }
}

#[component]
fn GradingUpload(on_saved: EventHandler<(GradingReportView, Vec<(String, String)>)>) -> Element {
    let mut scan_input = use_signal(|| None::<String>);
    let mut scan_kind = use_signal(|| None::<String>);
    let mut card = use_signal(|| None::<CardIdentification>);
    let mut front = use_signal(|| None::<String>);
    let mut back = use_signal(|| None::<String>);
    let mut sides = use_signal(|| vec![None::<String>, None::<String>, None::<String>, None::<String>]);
    let mut screenshots = use_signal(Vec::<String>::new);
    let mut scanning = use_signal(|| false);
    let mut evaluating = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut pick_error = use_signal(|| None::<String>);
    let mut pick_target = use_signal(|| None::<PickTarget>);

    let reset = EventHandler::new(move |_: ()| {
        scan_input.set(None);
        scan_kind.set(None);
        card.set(None);
        front.set(None);
        back.set(None);
        sides.set(vec![None, None, None, None]);
        screenshots.set(Vec::new());
        scanning.set(false);
        evaluating.set(false);
        error.set(None);
        pick_error.set(None);
        pick_target.set(None);
    });

    crate::android_picker::use_photo_result(move |result| {
        let target = pick_target();
        pick_target.set(None);
        match result {
            Ok(image) => match target {
                Some(PickTarget::Initial) => {
                    error.set(None);
                    pick_error.set(None);
                    scan_input.set(Some(image));
                }
                Some(PickTarget::Back) => {
                    back.set(Some(image));
                    pick_error.set(None);
                }
                Some(PickTarget::Side(index)) if index < 4 => {
                    let mut next = sides();
                    next[index] = Some(image);
                    sides.set(next);
                    pick_error.set(None);
                }
                Some(PickTarget::Screenshot) => {
                    let mut next = screenshots();
                    if next.len() < 4 {
                        next.push(image);
                        screenshots.set(next);
                        pick_error.set(None);
                    } else {
                        pick_error.set(Some("Máximo de 4 prints.".to_string()));
                    }
                }
                _ => {}
            },
            Err(message) => pick_error.set(Some(message)),
        }
    });

    use_effect(move || {
        let Some(image) = scan_input() else {
            return;
        };
        scan_input.set(None);
        scanning.set(true);
        error.set(None);
        let request_image = image.clone();
        spawn(async move {
            match api::post::<GradingIdentifyResponse, _>("/api/grading/identify", &json!({ "image": request_image }))
                .await
            {
                Ok(response) => {
                    let scan = response.scan;
                    match scan.kind.as_str() {
                        "card" => match scan.card {
                            Some(identification) if identification.identified => {
                                card.set(Some(identification));
                                front.set(Some(image));
                                scan_kind.set(Some("card".to_string()));
                            }
                            Some(identification) => {
                                let message = if identification.notes.trim().is_empty() {
                                    "Não consegui reconhecer esta carta no catálogo. Envie uma foto mais nítida da frente."
                                        .to_string()
                                } else {
                                    identification.notes
                                };
                                error.set(Some(message));
                            }
                            None => error.set(Some(
                                "Não consegui reconhecer esta carta no catálogo. Envie uma foto mais nítida da frente."
                                    .to_string(),
                            )),
                        },
                        "game" => {
                            screenshots.set(vec![image]);
                            scan_kind.set(Some("game".to_string()));
                        }
                        _ => {
                            let message = if scan.notes.trim().is_empty() {
                                "Não reconheci uma carta nem um print de summary. Envie outra foto.".to_string()
                            } else {
                                scan.notes
                            };
                            error.set(Some(message));
                        }
                    }
                }
                Err(failure) => error.set(Some(error_text(&failure))),
            }
            scanning.set(false);
        });
    });

    let submit_card = move |_: MouseEvent| {
        if evaluating() {
            return;
        }
        let (Some(card_info), Some(front_image), Some(back_image)) = (card(), front(), back()) else {
            return;
        };
        let side_images = sides();
        let Some(side_values) = side_images.into_iter().collect::<Option<Vec<String>>>() else {
            return;
        };
        if side_values.len() != 4 {
            return;
        }
        evaluating.set(true);
        error.set(None);
        pick_error.set(None);
        let mut photos = vec![
            ("Frente".to_string(), front_image.clone()),
            ("Verso".to_string(), back_image.clone()),
        ];
        for (label, image) in SIDE_SLOTS.iter().zip(side_values.iter()) {
            photos.push((label.to_string(), image.clone()));
        }
        let body = json!({
            "card": card_info,
            "front": front_image,
            "back": back_image,
            "sides": side_values,
        });
        spawn(async move {
            match api::post::<GradingReportResponse, _>("/api/grading/card/evaluate", &body).await {
                Ok(response) => on_saved.call((response.report, photos)),
                Err(failure) => error.set(Some(error_text(&failure))),
            }
            evaluating.set(false);
        });
    };

    let submit_game = move |_: MouseEvent| {
        if evaluating() {
            return;
        }
        let images = screenshots();
        if images.is_empty() || images.len() > 4 {
            return;
        }
        evaluating.set(true);
        error.set(None);
        pick_error.set(None);
        let photos = images
            .iter()
            .enumerate()
            .map(|(index, image)| (format!("Print {}", index + 1), image.clone()))
            .collect::<Vec<_>>();
        let body = json!({ "images": images });
        spawn(async move {
            match api::post::<GradingReportResponse, _>("/api/grading/game/evaluate", &body).await {
                Ok(response) => on_saved.call((response.report, photos)),
                Err(failure) => error.set(Some(error_text(&failure))),
            }
            evaluating.set(false);
        });
    };

    let active_kind = scan_kind();
    let card_info = card();
    let front_snapshot = front();
    let back_snapshot = back();
    let sides_snapshot = sides();
    let screenshots_snapshot = screenshots();
    let card_photo_count = usize::from(front_snapshot.is_some())
        + usize::from(back_snapshot.is_some())
        + sides_snapshot.iter().filter(|image| image.is_some()).count();
    let card_ready = card_photo_count == 6;

    rsx! {
        div { class: "dex-panel grading-panel",
            if let Some(message) = pick_error() {
                p { role: "alert", class: "grading-alert", {message} }
            }
            if let Some(message) = error() {
                p { role: "alert", class: "grading-alert", {message} }
            }
            if active_kind.is_none() {
                div { class: "grading-stage grading-upload-start",
                    h2 { class: "grading-stage-title", "Enviar foto ou print" }
                    p { class: "grading-muted",
                        "Envie uma foto da frente de uma carta ou um print da tela de summary de um Pokémon de videogame. O Ziken reconhece o tipo de imagem e, para cartas, identifica a carta no catálogo automaticamente. Não há campos para preencher."
                    }
                    if scanning() {
                        p { role: "status", class: "grading-status", "Reconhecendo a imagem com a IA…" }
                    } else {
                        PhotoPicker {
                            label: "Escolher foto ou print".to_string(),
                            disabled: scanning(),
                            on_pick: move |image| {
                                error.set(None);
                                pick_error.set(None);
                                scan_input.set(Some(image));
                            },
                            on_error: move |message| pick_error.set(Some(message)),
                            on_native_request: move |_| pick_target.set(Some(PickTarget::Initial)),
                        }
                    }
                    p { class: "grading-muted grading-small",
                        "Carta: frente, verso e os 4 lados são obrigatórios. Videogame: mínimo 1 print da tela de summary, até 4 prints."
                    }
                }
            }
            if active_kind.as_deref() == Some("card") {
                div { class: "grading-stage",
                    if let Some(card_info) = card_info {
                        div { class: "grading-recognized",
                            if let Some(image) = front_snapshot.clone() {
                                img { src: "{image}", alt: "Frente da carta reconhecida", class: "grading-recognized-img" }
                            }
                            div { class: "grading-recognized-copy",
                                p { class: "dex-page-kicker", "CARTA RECONHECIDA NO CATÁLOGO" }
                                h2 { class: "grading-stage-title", {card_info.name.clone()} }
                                dl { class: "grading-facts",
                                    if !card_info.set_name.is_empty() {
                                        div { dt { "Coleção" } dd { {card_info.set_name.clone()} } }
                                    }
                                    if !card_info.number.is_empty() {
                                        div { dt { "Número" } dd { {card_info.number.clone()} } }
                                    }
                                    if !card_info.set_code.is_empty() {
                                        div { dt { "Código" } dd { {card_info.set_code.clone()} } }
                                    }
                                    if !card_info.language.is_empty() {
                                        div { dt { "Idioma" } dd { {card_info.language.clone()} } }
                                    }
                                    if !card_info.rarity.is_empty() {
                                        div { dt { "Raridade" } dd { {card_info.rarity.clone()} } }
                                    }
                                }
                                p { class: "grading-muted grading-small", "Reconhecimento automático pelo catálogo interno, sem campos para editar." }
                            }
                        }
                    }
                    h3 { class: "grading-subtitle", {format!("Fotos obrigatórias ({card_photo_count} de 6)")} }
                    div { class: "grading-photo-form-grid",
                        div { class: "grading-photo-slot",
                            span { class: "grading-slot-label", "Frente" }
                            if let Some(image) = front_snapshot.clone() {
                                img { src: "{image}", alt: "Frente da carta", class: "grading-slot-img" }
                            }
                        }
                        div { class: "grading-photo-slot",
                            span { class: "grading-slot-label", "Verso *" }
                            if let Some(image) = back_snapshot.clone() {
                                img { src: "{image}", alt: "Verso da carta", class: "grading-slot-img" }
                            }
                            PhotoPicker {
                                label: pick_label(back_snapshot.is_some()),
                                compact: true,
                                disabled: evaluating(),
                                on_pick: move |image| {
                                    back.set(Some(image));
                                    pick_error.set(None);
                                },
                                on_error: move |message| pick_error.set(Some(message)),
                                on_native_request: move |_| pick_target.set(Some(PickTarget::Back)),
                            }
                        }
                        for (index, label) in SIDE_SLOTS.iter().enumerate() {
                            div { key: "{label}", class: "grading-photo-slot",
                                span { class: "grading-slot-label", "{label} *" }
                                if let Some(image) = sides_snapshot[index].clone() {
                                    img { src: "{image}", alt: "{label} da carta", class: "grading-slot-img" }
                                }
                                PhotoPicker {
                                    label: pick_label(sides_snapshot[index].is_some()),
                                    compact: true,
                                    disabled: evaluating(),
                                    on_pick: move |image| {
                                        let mut next = sides();
                                        next[index] = Some(image);
                                        sides.set(next);
                                        pick_error.set(None);
                                    },
                                    on_error: move |message| pick_error.set(Some(message)),
                                    on_native_request: move |_| pick_target.set(Some(PickTarget::Side(index))),
                                }
                            }
                        }
                    }
                    if evaluating() {
                        p { role: "status", class: "grading-status", "Gerando o laudo ZKN…" }
                    }
                    div { class: "grading-actions",
                        Button {
                            kind: ButtonKind::Primary,
                            disabled: evaluating() || !card_ready,
                            onclick: submit_card,
                            if evaluating() { "Avaliando…" } else { "Avaliar carta" }
                        }
                        Button {
                            kind: ButtonKind::Secondary,
                            disabled: evaluating(),
                            onclick: move |_| reset.call(()),
                            "Trocar foto inicial"
                        }
                    }
                }
            }
            if active_kind.as_deref() == Some("game") {
                div { class: "grading-stage",
                    h2 { class: "grading-stage-title", "Print de summary reconhecido" }
                    p { class: "grading-muted",
                        "Envie até 4 prints da tela de summary. A IA lê somente o que estiver visível e marca como não confirmado o que não aparecer no print."
                    }
                    div { class: "grading-photo-grid grading-screens-grid",
                        for (index, image) in screenshots_snapshot.iter().enumerate() {
                            figure { key: "{index}", class: "grading-photo",
                                img { src: "{image}", alt: "Print de summary {index + 1}", loading: "lazy", decoding: "async" }
                                figcaption {
                                    {format!("Print {}", index + 1)}
                                    if screenshots_snapshot.len() > 1 {
                                        Button {
                                            kind: ButtonKind::Ghost,
                                            class: "grading-slot-remove".to_string(),
                                            disabled: evaluating(),
                                            onclick: move |_| {
                                                let mut next = screenshots();
                                                if index < next.len() && next.len() > 1 {
                                                    next.remove(index);
                                                    screenshots.set(next);
                                                }
                                            },
                                            "Remover"
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if screenshots_snapshot.len() < 4 {
                        div { class: "grading-add-shot",
                            PhotoPicker {
                                label: format!("Adicionar print ({}/4)", screenshots_snapshot.len()),
                                compact: true,
                                disabled: evaluating() || scanning(),
                                on_pick: move |image| {
                                    let mut next = screenshots();
                                    if next.len() < 4 {
                                        next.push(image);
                                        screenshots.set(next);
                                        pick_error.set(None);
                                    }
                                },
                                on_error: move |message| pick_error.set(Some(message)),
                                on_native_request: move |_| pick_target.set(Some(PickTarget::Screenshot)),
                            }
                        }
                    }
                    if evaluating() {
                        p { role: "status", class: "grading-status", "Gerando o laudo ZKN…" }
                    }
                    div { class: "grading-actions",
                        Button {
                            kind: ButtonKind::Primary,
                            disabled: evaluating() || screenshots_snapshot.is_empty(),
                            onclick: submit_game,
                            if evaluating() { "Avaliando…" } else { "Avaliar Pokémon" }
                        }
                        Button {
                            kind: ButtonKind::Secondary,
                            disabled: evaluating(),
                            onclick: move |_| reset.call(()),
                            "Trocar print inicial"
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn CertificatePage(code: String) -> Element {
    let path_code = code.clone();
    let resource = use_resource(use_reactive!(|(path_code)| async move {
        api::get::<GradingCertificateResponse>(&format!("/api/certificados/{}", urlencoding::encode(&path_code))).await
    }));
    let snapshot = resource.read().clone();

    match snapshot {
        None => rsx! {
            document::Title { "Certificado · Ziken Grade" }
            document::Meta { name: "robots", content: "noindex, nofollow" }
            PageSkeleton {}
        },
        Some(Err(error)) => rsx! {
            document::Title { "Certificado não encontrado · Ziken Grade" }
            document::Meta { name: "robots", content: "noindex, nofollow" }
            PokedexPage { title: "Certificado".to_string(), kicker: "ZIKEN GRADE · LAUDO VIRTUAL".to_string(),
                div { class: "dex-panel grading-cert-missing",
                    p { class: "dex-page-kicker", "LINK NÃO LISTADO" }
                    h2 { class: "grading-gate-title", "Certificado não encontrado" }
                    p { {error.message.clone()} }
                    p { class: "grading-muted", "Confira se o código do certificado está completo. O link é público, mas não aparece em buscas." }
                    div { class: "dex-inline",
                        Link { to: "/avaliacao", class: "os-primary-btn", "Ir para a avaliação" }
                        Link { to: "/", class: "dex-btn", "Voltar ao início" }
                    }
                }
            }
        },
        Some(Ok(data)) => {
            let report = data.report;
            let title = format!("Certificado {} · Ziken Grade", report.certificate_code);
            rsx! {
                document::Title { {title} }
                document::Meta { name: "robots", content: "noindex, nofollow" }
                PokedexPage {
                    title: "Certificado Ziken Grade".to_string(),
                    kicker: "LAUDO VIRTUAL · LINK PÚBLICO NÃO LISTADO".to_string(),
                    meta: Some(report.certificate_code.clone()),
                    CertificatePanel { report }
                }
            }
        }
    }
}
