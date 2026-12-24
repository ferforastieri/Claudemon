use dioxus::prelude::*;
use serde_json::{Value, json};

use crate::api;
use crate::components::{
    Button, ButtonKind, CertificatePanel, EmptyState, ErrorState, FormField, GradingResultPanel, PageSkeleton,
    PhotoPicker, PokedexPage, Textarea,
};
use crate::format::format_date;
use crate::types::{
    CardIdentification, GradingCertificateResponse, GradingHistoryData, GradingIdentifyResponse, GradingReportResponse,
    GradingReportSummary, GradingReportView,
};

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
                        "O Ziken Grade avalia cartas e Pokémon de jogos com IA, salva cada laudo na sua conta e gera um certificado digital com link público não listado. Entre na sua conta para começar."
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
                kicker: "ZIKEN GRADE · CARTAS E POKÉMON DE JOGO".to_string(),
                meta: Some("ESCALA ZKN 0 A ZKN 10".to_string()),
                p { class: "grading-intro",
                    "Avalie o estado de uma carta com fotos ou a raridade de um Pokémon de videogame. Cada laudo é salvo na sua conta, recebe uma nota ZKN 0 a ZKN 10 e gera um certificado digital com link público não listado. Laudo virtual, não é certificação oficial PSA, TAG ou similar."
                }
                GradingWorkspace { initial_reports: data.reports.clone() }
            }
        },
    }
}

#[component]
fn GradingWorkspace(initial_reports: Vec<GradingReportSummary>) -> Element {
    let mut tab = use_signal(|| "cards".to_string());
    let mut reports = use_signal(|| initial_reports);
    let mut result = use_signal(|| None::<GradingReportView>);
    let mut result_photos = use_signal(Vec::<(String, String)>::new);
    let mut detail_loading = use_signal(|| false);
    let mut detail_error = use_signal(|| None::<String>);

    let on_saved = EventHandler::new(move |(report, photos): (GradingReportView, Vec<(String, String)>)| {
        tab.set(if report.kind == "game" { "games" } else { "cards" }.to_string());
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

    let select_tab = EventHandler::new(move |next: &'static str| {
        tab.set(next.to_string());
        result.set(None);
        result_photos.set(Vec::new());
        detail_error.set(None);
    });

    let reports_snapshot = reports();
    let active_tab = tab();
    let current_result = result();

    rsx! {
        nav { class: "grading-tabs", aria_label: "Modos de avaliação",
            button {
                r#type: "button",
                class: if active_tab == "cards" { "grading-tab is-active" } else { "grading-tab" },
                aria_current: (active_tab == "cards").then_some("page"),
                onclick: move |_| select_tab.call("cards"),
                "Avaliar carta"
            }
            button {
                r#type: "button",
                class: if active_tab == "games" { "grading-tab is-active" } else { "grading-tab" },
                aria_current: (active_tab == "games").then_some("page"),
                onclick: move |_| select_tab.call("games"),
                "Avaliar Pokémon de jogo"
            }
            button {
                r#type: "button",
                class: if active_tab == "history" { "grading-tab is-active" } else { "grading-tab" },
                aria_current: (active_tab == "history").then_some("page"),
                onclick: move |_| select_tab.call("history"),
                {format!("Meus laudos ({})", reports_snapshot.len())}
            }
        }

        if let Some(report) = current_result {
            div { class: "grading-result-actions",
                Button {
                    kind: ButtonKind::Primary,
                    onclick: {
                        let kind = report.kind.clone();
                        move |_| {
                            let next = if kind == "game" { "games" } else { "cards" };
                            result.set(None);
                            result_photos.set(Vec::new());
                            tab.set(next.to_string());
                        }
                    },
                    "Novo laudo"
                }
                Button {
                    kind: ButtonKind::Secondary,
                    onclick: move |_| select_tab.call("history"),
                    "Meus laudos"
                }
            }
            GradingResultPanel { report: report.clone(), photos: result_photos() }
        } else {
            match active_tab.as_str() {
                "games" => rsx! { GameGradingForm { on_saved } },
                "history" => rsx! {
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
                                description: Some("Avalie uma carta ou um Pokémon de jogo para criar o primeiro laudo Ziken Grade.".to_string()),
                                action: rsx! {
                                    Button { kind: ButtonKind::Primary, onclick: move |_| select_tab.call("cards"), "Avaliar uma carta" }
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
                                                if item.kind == "card" { "Carta" } else { "Jogo" }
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
                },
                _ => rsx! { CardGradingForm { on_saved } },
            }
        }
    }
}

#[derive(Clone, PartialEq)]
enum CardStage {
    Front,
    Details,
    Photos,
}

#[derive(Clone, Copy, PartialEq)]
enum PickTarget {
    Front,
    Back,
    Extra,
}

#[derive(Clone, PartialEq)]
struct ExtraPhoto {
    slot: String,
    data_url: String,
}

const EXTRA_SLOTS: [&str; 9] = [
    "Lado esquerdo",
    "Lado direito",
    "Borda superior",
    "Borda inferior",
    "Canto superior esquerdo",
    "Canto superior direito",
    "Canto inferior esquerdo",
    "Canto inferior direito",
    "Outro detalhe",
];

#[component]
fn CardGradingForm(on_saved: EventHandler<(GradingReportView, Vec<(String, String)>)>) -> Element {
    let pending = use_hook(crate::grading_pending::take_pending_front);
    let mut stage = use_signal(|| CardStage::Front);
    let mut front = use_signal(|| pending);
    let mut back = use_signal(|| None::<String>);
    let mut extras = use_signal(Vec::<ExtraPhoto>::new);
    let mut extra_slot = use_signal(|| EXTRA_SLOTS[0].to_string());
    let mut pick_target = use_signal(|| None::<PickTarget>);
    let mut identified = use_signal(|| false);
    let mut name = use_signal(String::new);
    let mut set_name = use_signal(String::new);
    let mut set_code = use_signal(String::new);
    let mut number = use_signal(String::new);
    let mut language = use_signal(String::new);
    let mut rarity = use_signal(String::new);
    let mut confidence = use_signal(|| "media".to_string());
    let mut notes = use_signal(String::new);
    let mut processing = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut pick_error = use_signal(|| None::<String>);
    let mut auto_started = use_signal(|| false);

    crate::android_picker::use_photo_result(move |result| {
        let target = pick_target();
        pick_target.set(None);
        match (result, target) {
            (Ok(image), Some(PickTarget::Front)) => {
                front.set(Some(image));
                error.set(None);
            }
            (Ok(image), Some(PickTarget::Back)) => {
                back.set(Some(image));
                pick_error.set(None);
            }
            (Ok(image), Some(PickTarget::Extra)) => {
                if extras().len() >= 4 {
                    pick_error.set(Some("Máximo de 4 fotos extras.".to_string()));
                } else {
                    let mut list = extras();
                    list.push(ExtraPhoto {
                        slot: extra_slot(),
                        data_url: image,
                    });
                    extras.set(list);
                    pick_error.set(None);
                }
            }
            (Err(message), _) => pick_error.set(Some(message)),
            _ => {}
        }
    });

    let run_identify = EventHandler::new(move |_: ()| {
        if processing() {
            return;
        }
        let Some(image) = front() else {
            error.set(Some("Escolha a foto da frente da carta.".to_string()));
            return;
        };
        processing.set(true);
        error.set(None);
        spawn(async move {
            match api::post::<GradingIdentifyResponse, _>("/api/grading/card/identify", &json!({ "image": image }))
                .await
            {
                Ok(response) => {
                    let info: CardIdentification = response.identification;
                    identified.set(info.identified);
                    name.set(info.name.clone());
                    set_name.set(info.set_name.clone());
                    set_code.set(info.set_code.clone());
                    number.set(info.number.clone());
                    language.set(info.language.clone());
                    rarity.set(info.rarity.clone());
                    confidence.set(info.confidence.clone());
                    notes.set(info.notes.clone());
                    stage.set(CardStage::Details);
                }
                Err(failure) => error.set(Some(error_text(&failure))),
            }
            processing.set(false);
        });
    });

    use_effect(move || {
        if !auto_started() && front().is_some() && stage() == CardStage::Front {
            auto_started.set(true);
            run_identify.call(());
        }
    });

    let pick_front_error = move |message: String| pick_error.set(Some(message));
    let pick_back_error = move |message: String| pick_error.set(Some(message));
    let pick_extra_error = move |message: String| pick_error.set(Some(message));

    let back_changed = move |image: String| {
        back.set(Some(image));
        pick_error.set(None);
    };
    let extra_changed = move |image: String| {
        if extras().len() >= 4 {
            pick_error.set(Some("Máximo de 4 fotos extras.".to_string()));
            return;
        }
        let mut list = extras();
        list.push(ExtraPhoto {
            slot: extra_slot(),
            data_url: image,
        });
        extras.set(list);
        pick_error.set(None);
    };

    let confirm_details = move |_| {
        if name().trim().is_empty() {
            error.set(Some("Informe o nome da carta para continuar.".to_string()));
            return;
        }
        error.set(None);
        stage.set(CardStage::Photos);
    };

    let submit_card = move |_| {
        if processing() {
            return;
        }
        let Some(front_image) = front() else {
            error.set(Some("Escolha a foto da frente da carta.".to_string()));
            return;
        };
        let Some(back_image) = back() else {
            pick_error.set(Some("A foto do verso é obrigatória.".to_string()));
            return;
        };
        let extra_list = extras();
        let photos = {
            let mut items = vec![
                ("Frente".to_string(), front_image.clone()),
                ("Verso".to_string(), back_image.clone()),
            ];
            for extra in &extra_list {
                items.push((extra.slot.clone(), extra.data_url.clone()));
            }
            items
        };
        let extras_json: Vec<Value> = extra_list
            .iter()
            .map(|extra| json!({ "slot": extra.slot, "image": extra.data_url }))
            .collect();
        let body = json!({
            "card": {
                "name": name().trim(),
                "setName": set_name().trim(),
                "setCode": set_code().trim(),
                "number": number().trim(),
                "language": language().trim(),
                "rarity": rarity().trim(),
                "confidence": confidence(),
                "notes": notes().trim(),
            },
            "front": front_image,
            "back": back_image,
            "extras": extras_json,
        });
        processing.set(true);
        error.set(None);
        pick_error.set(None);
        spawn(async move {
            match api::post::<GradingReportResponse, _>("/api/grading/card/evaluate", &body).await {
                Ok(response) => on_saved.call((response.report, photos)),
                Err(failure) => error.set(Some(error_text(&failure))),
            }
            processing.set(false);
        });
    };

    let current_stage = stage();
    let front_preview = front();
    let back_preview = back();
    let extra_list = extras();

    rsx! {
        div { class: "dex-panel grading-panel",
            ol { class: "grading-steps", aria_label: "Etapas da avaliação de carta",
                li { class: if current_stage == CardStage::Front { "is-current" } else { "" }, "1. Frente" }
                li { class: if current_stage == CardStage::Details { "is-current" } else { "" }, "2. Confirmar carta" }
                li { class: if current_stage == CardStage::Photos { "is-current" } else { "" }, "3. Verso e extras" }
            }
            if let Some(message) = pick_error() {
                p { role: "alert", class: "grading-alert", {message} }
            }
            if let Some(message) = error() {
                p { role: "alert", class: "grading-alert", {message} }
            }

            {match current_stage {
                CardStage::Front => rsx! {
                    div { class: "grading-stage",
                        h2 { class: "grading-stage-title", "Foto da frente" }
                        p { class: "grading-muted", "Envie uma foto nítida da frente da carta. A IA identifica nome, coleção, número e idioma para você confirmar antes de pedir o verso." }
                        if let Some(image) = front_preview.clone() {
                            div { class: "grading-preview-wrap",
                                img { src: "{image}", alt: "Foto da frente da carta", class: "grading-preview-img" }
                                p { class: "grading-preview-caption", "Frente selecionada" }
                            }
                            if processing() {
                                p { role: "status", class: "grading-status", "Analisando a frente com a IA…" }
                            }
                            div { class: "grading-actions",
                                Button {
                                    kind: ButtonKind::Primary,
                                    disabled: processing(),
                                    onclick: move |_| run_identify.call(()),
                                    if processing() { "Identificando…" } else { "Identificar carta" }
                                }
                                Button {
                                    kind: ButtonKind::Secondary,
                                    disabled: processing(),
                                    onclick: move |_| {
                                        front.set(None);
                                        error.set(None);
                                        pick_error.set(None);
                                        auto_started.set(true);
                                    },
                                    "Trocar foto"
                                }
                            }
                        } else {
                            PhotoPicker {
                                label: "Escolher foto da frente".to_string(),
                                disabled: processing(),
                                on_pick: move |image| {
                                    front.set(Some(image));
                                    error.set(None);
                                    pick_error.set(None);
                                },
                                on_error: pick_front_error,
                                on_native_request: move |_| pick_target.set(Some(PickTarget::Front)),
                            }
                            p { class: "grading-muted grading-small", "JPEG, PNG ou WebP, até 6 MB por foto." }
                        }
                    }
                },
                CardStage::Details => rsx! {
                    div { class: "grading-stage",
                        h2 { class: "grading-stage-title", "Confirme a carta" }
                        if !identified() {
                            p { role: "status", class: "grading-alert grading-alert-soft",
                                "A IA não conseguiu identificar a carta com segurança. Corrija ou preencha os dados abaixo para continuar."
                            }
                        } else {
                            p { class: "grading-muted", "Confira os dados identificados pela IA e corrija se necessário." }
                        }
                        if let Some(image) = front_preview.clone() {
                            img { src: "{image}", alt: "Frente da carta", class: "grading-thumb-front" }
                        }
                        div { class: "grading-form-grid",
                            FormField {
                                label: "Nome da carta *".to_string(),
                                name: "grading-name".to_string(),
                                value: "{name}",
                                required: true,
                                oninput: move |value| name.set(value),
                            }
                            FormField {
                                label: "Coleção".to_string(),
                                name: "grading-set".to_string(),
                                value: "{set_name}",
                                oninput: move |value| set_name.set(value),
                            }
                            FormField {
                                label: "Código da coleção".to_string(),
                                name: "grading-set-code".to_string(),
                                value: "{set_code}",
                                oninput: move |value| set_code.set(value),
                            }
                            FormField {
                                label: "Número".to_string(),
                                name: "grading-number".to_string(),
                                value: "{number}",
                                oninput: move |value| number.set(value),
                            }
                            FormField {
                                label: "Idioma".to_string(),
                                name: "grading-language".to_string(),
                                value: "{language}",
                                oninput: move |value| language.set(value),
                            }
                            FormField {
                                label: "Raridade".to_string(),
                                name: "grading-rarity".to_string(),
                                value: "{rarity}",
                                oninput: move |value| rarity.set(value),
                            }
                        }
                        if !notes().trim().is_empty() {
                            p { class: "grading-muted grading-small", "Observação da IA: {notes}" }
                        }
                        p { class: "grading-muted grading-small", "Confiança da identificação: " {confidence()} }
                        div { class: "grading-actions",
                            Button {
                                kind: ButtonKind::Primary,
                                onclick: confirm_details,
                                "Confirmar dados e escolher verso"
                            }
                            Button {
                                kind: ButtonKind::Secondary,
                                onclick: move |_| {
                                    front.set(None);
                                    error.set(None);
                                    pick_error.set(None);
                                    stage.set(CardStage::Front);
                                },
                                "Trocar foto da frente"
                            }
                        }
                    }
                },
                CardStage::Photos => rsx! {
                    div { class: "grading-stage",
                        h2 { class: "grading-stage-title", "Verso e fotos extras" }
                        p { class: "grading-muted", "O verso é obrigatório. Até 4 fotos extras de lados, bordas e cantos ajudam a IA a avaliar melhor; sem extras a confiança pode ser menor." }
                        div { class: "grading-photo-form-grid",
                            div { class: "grading-photo-slot",
                                span { class: "grading-slot-label", "Frente" }
                                if let Some(image) = front_preview.clone() {
                                    img { src: "{image}", alt: "Frente da carta", class: "grading-slot-img" }
                                }
                            }
                            div { class: "grading-photo-slot",
                                span { class: "grading-slot-label", "Verso *" }
                                if let Some(image) = back_preview.clone() {
                                    img { src: "{image}", alt: "Verso da carta", class: "grading-slot-img" }
                                    Button {
                                        kind: ButtonKind::Ghost,
                                        class: "grading-slot-remove".to_string(),
                                        onclick: move |_| back.set(None),
                                        "Trocar verso"
                                    }
                                } else {
                                    PhotoPicker {
                                        label: "Escolher verso".to_string(),
                                        compact: true,
                                        on_pick: back_changed,
                                        on_error: pick_back_error,
                                        on_native_request: move |_| pick_target.set(Some(PickTarget::Back)),
                                    }
                                }
                            }
                        }
                        div { class: "grading-extras",
                            div { class: "grading-extras-head",
                                h3 { "Fotos extras opcionais ({extra_list.len()}/4)" }
                            }
                            if extra_list.is_empty() {
                                p { class: "grading-muted grading-small", "Nenhuma foto extra adicionada ainda." }
                            } else {
                                div { class: "grading-extra-list",
                                    for (index, extra) in extra_list.iter().enumerate() {
                                        div { key: "{index}", class: "grading-extra-item",
                                            img { src: "{extra.data_url}", alt: "Foto extra: {extra.slot}", class: "grading-extra-img" }
                                            span { class: "grading-extra-copy",
                                                b { {extra.slot.clone()} }
                                            }
                                            Button {
                                                kind: ButtonKind::Ghost,
                                                class: "grading-slot-remove".to_string(),
                                                onclick: {
                                                    let mut extras_signal = extras;
                                                    move |_| {
                                                        let mut list = extras_signal();
                                                        if index < list.len() {
                                                            list.remove(index);
                                                            extras_signal.set(list);
                                                        }
                                                    }
                                                },
                                                "Remover"
                                            }
                                        }
                                    }
                                }
                            }
                            if extra_list.len() < 4 {
                                div { class: "grading-extra-add",
                                    label { class: "grading-select-label", r#for: "grading-extra-slot", "Tipo de foto extra" }
                                    select {
                                        id: "grading-extra-slot",
                                        class: "dex-select",
                                        value: "{extra_slot}",
                                        onchange: move |event| extra_slot.set(event.value()),
                                        for slot in EXTRA_SLOTS {
                                            option { key: "{slot}", value: "{slot}", {slot} }
                                        }
                                    }
                                    PhotoPicker {
                                        label: "Adicionar foto extra".to_string(),
                                        compact: true,
                                        disabled: processing(),
                                        on_pick: extra_changed,
                                        on_error: pick_extra_error,
                                        on_native_request: move |_| pick_target.set(Some(PickTarget::Extra)),
                                    }
                                }
                            } else {
                                p { class: "grading-muted grading-small", "Limite de 4 fotos extras atingido." }
                            }
                        }
                        if processing() {
                            p { role: "status", class: "grading-status", "Gerando o laudo ZKN…" }
                        }
                        div { class: "grading-actions",
                            Button {
                                kind: ButtonKind::Primary,
                                disabled: back_preview.is_none() || processing(),
                                onclick: submit_card,
                                if processing() { "Gerando laudo…" } else { "Gerar laudo ZKN" }
                            }
                            Button {
                                kind: ButtonKind::Secondary,
                                disabled: processing(),
                                onclick: move |_| stage.set(CardStage::Details),
                                "Voltar aos dados da carta"
                            }
                        }
                    }
                },
            }}
        }
    }
}

#[component]
fn GameGradingForm(on_saved: EventHandler<(GradingReportView, Vec<(String, String)>)>) -> Element {
    let mut pokemon = use_signal(String::new);
    let mut game = use_signal(String::new);
    let mut origin = use_signal(String::new);
    let mut year = use_signal(String::new);
    let mut shiny = use_signal(|| false);
    let mut event = use_signal(String::new);
    let mut ribbon = use_signal(String::new);
    let mut ball = use_signal(String::new);
    let mut level = use_signal(String::new);
    let mut notes = use_signal(String::new);
    let mut photo = use_signal(|| None::<String>);
    let mut pick_target = use_signal(|| false);
    let mut processing = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut pick_error = use_signal(|| None::<String>);

    crate::android_picker::use_photo_result(move |result| {
        if !pick_target() {
            return;
        }
        pick_target.set(false);
        match result {
            Ok(image) => {
                photo.set(Some(image));
                pick_error.set(None);
            }
            Err(message) => pick_error.set(Some(message)),
        }
    });

    let submit_game = move |_| {
        if processing() {
            return;
        }
        if pokemon().trim().is_empty() {
            error.set(Some("Informe o Pokémon.".to_string()));
            return;
        }
        if game().trim().is_empty() {
            error.set(Some("Informe o jogo ou a origem.".to_string()));
            return;
        }
        let year_value = match year().trim() {
            "" => Value::Null,
            text => match text.parse::<i64>() {
                Ok(value) => json!(value),
                Err(_) => {
                    error.set(Some("Ano inválido. Use um número entre 1996 e 2100.".to_string()));
                    return;
                }
            },
        };
        let level_value = match level().trim() {
            "" => Value::Null,
            text => match text.parse::<i64>() {
                Ok(value) => json!(value),
                Err(_) => {
                    error.set(Some("Nível inválido. Use um número entre 1 e 100.".to_string()));
                    return;
                }
            },
        };
        let selected_photo = photo();
        let photos = selected_photo
            .clone()
            .map(|image| vec![("Foto no jogo".to_string(), image)])
            .unwrap_or_default();
        let body = json!({
            "pokemon": pokemon().trim(),
            "game": game().trim(),
            "origin": origin().trim(),
            "year": year_value,
            "shiny": shiny(),
            "event": event().trim(),
            "ribbon": ribbon().trim(),
            "ball": ball().trim(),
            "level": level_value,
            "notes": notes().trim(),
            "photo": selected_photo,
        });
        processing.set(true);
        error.set(None);
        pick_error.set(None);
        spawn(async move {
            match api::post::<GradingReportResponse, _>("/api/grading/game/evaluate", &body).await {
                Ok(response) => on_saved.call((response.report, photos)),
                Err(failure) => error.set(Some(error_text(&failure))),
            }
            processing.set(false);
        });
    };

    let selected_photo = photo();

    rsx! {
        div { class: "dex-panel grading-panel",
            h2 { class: "grading-stage-title", "Pokémon de videogame" }
            p { class: "grading-muted", "Informe os dados do Pokémon e do jogo. A IA avalia raridade e indícios com base no que foi informado, sem garantir legitimidade. Quando faltar informação confiável, o laudo marca “não confirmado”." }
            if let Some(message) = pick_error() {
                p { role: "alert", class: "grading-alert", {message} }
            }
            if let Some(message) = error() {
                p { role: "alert", class: "grading-alert", {message} }
            }
            div { class: "grading-form-grid",
                FormField {
                    label: "Pokémon *".to_string(),
                    name: "grading-game-pokemon".to_string(),
                    value: "{pokemon}",
                    placeholder: "Ex.: Mew".to_string(),
                    required: true,
                    oninput: move |value| pokemon.set(value),
                }
                FormField {
                    label: "Jogo de origem *".to_string(),
                    name: "grading-game-title".to_string(),
                    value: "{game}",
                    placeholder: "Ex.: Pokémon Emerald".to_string(),
                    required: true,
                    oninput: move |value| game.set(value),
                }
                FormField {
                    label: "Origem / contexto".to_string(),
                    name: "grading-game-origin".to_string(),
                    value: "{origin}",
                    placeholder: "Ex.: evento, selvagem, troca, Pokémon GO, HOME".to_string(),
                    oninput: move |value| origin.set(value),
                }
                FormField {
                    label: "Ano".to_string(),
                    name: "grading-game-year".to_string(),
                    input_type: "number".to_string(),
                    value: "{year}",
                    placeholder: "Ex.: 2005".to_string(),
                    oninput: move |value| year.set(value),
                }
                FormField {
                    label: "Nível".to_string(),
                    name: "grading-game-level".to_string(),
                    input_type: "number".to_string(),
                    value: "{level}",
                    placeholder: "1 a 100".to_string(),
                    oninput: move |value| level.set(value),
                }
                FormField {
                    label: "Bola".to_string(),
                    name: "grading-game-ball".to_string(),
                    value: "{ball}",
                    placeholder: "Ex.: Master Ball".to_string(),
                    oninput: move |value| ball.set(value),
                }
                FormField {
                    label: "Evento".to_string(),
                    name: "grading-game-event".to_string(),
                    value: "{event}",
                    placeholder: "Nome do evento, se souber".to_string(),
                    oninput: move |value| event.set(value),
                }
                FormField {
                    label: "Ribbon / marca".to_string(),
                    name: "grading-game-ribbon".to_string(),
                    value: "{ribbon}",
                    placeholder: "Ex.: Ribbon clássico, marca de origem".to_string(),
                    oninput: move |value| ribbon.set(value),
                }
            }
            label { class: "grading-check",
                input {
                    r#type: "checkbox",
                    checked: shiny(),
                    onchange: move |event| shiny.set(event.checked()),
                }
                span { "É shiny" }
            }
            label { class: "block grading-notes", r#for: "grading-game-notes",
                span { class: "t-label text-[0.6rem]", "Observações" }
                Textarea {
                    id: "grading-game-notes".to_string(),
                    value: "{notes}",
                    rows: "3".to_string(),
                    placeholder: "Detalhes que ajudem a avaliar raridade e procedência".to_string(),
                    oninput: move |value| notes.set(value),
                }
            }
            div { class: "grading-photo-optional",
                span { class: "grading-slot-label", "Foto opcional do Pokémon no jogo" }
                if let Some(image) = selected_photo.clone() {
                    div { class: "grading-preview-wrap grading-preview-inline",
                        img { src: "{image}", alt: "Foto do Pokémon no jogo", class: "grading-preview-img" }
                        Button {
                            kind: ButtonKind::Secondary,
                            onclick: move |_| {
                                photo.set(None);
                                pick_error.set(None);
                            },
                            "Remover foto"
                        }
                    }
                } else {
                    PhotoPicker {
                        label: "Anexar foto opcional".to_string(),
                        disabled: processing(),
                        on_pick: move |image| {
                            photo.set(Some(image));
                            pick_error.set(None);
                        },
                        on_error: move |message| pick_error.set(Some(message)),
                        on_native_request: move |_| pick_target.set(true),
                    }
                }
            }
            if processing() {
                p { role: "status", class: "grading-status", "Avaliando raridade com a IA…" }
            }
            div { class: "grading-actions",
                Button {
                    kind: ButtonKind::Primary,
                    disabled: processing(),
                    onclick: submit_game,
                    if processing() { "Avaliando…" } else { "Avaliar raridade ZKN" }
                }
            }
            p { class: "grading-disclaimer grading-small",
                "A avaliação mede raridade e indícios com base nos dados e na foto opcional. Não confirma autenticidade, legitimidade ou procedência e não é certificação oficial."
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
