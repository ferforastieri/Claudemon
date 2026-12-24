use std::collections::BTreeMap;

use dioxus::prelude::*;
use serde::Serialize;
use serde_json::json;

use crate::api;
use crate::components::layout::use_app_state;
use crate::components::sprite::{PokedexSprite, PokemonSprite};
use crate::components::{ErrorState, FocusInput, PageSkeleton, PokedexBack, PokedexPage, StatusBanner, TeamSlots};
use crate::format::{format_date, title_case};
use crate::types::{
    DamageResult, MutationResponse, PokemonOption, PublicTeamData, Spread, TeamAnalysisData, TeamFormData, TeamOptions,
    TeamShowData, TeamSlot, TeamView, TeamsIndexData,
};

#[component]
pub fn TeamsIndex() -> Element {
    let resource = use_resource(|| async move { api::get::<TeamsIndexData>("/api/teams").await });
    let snapshot = resource.read().clone();

    match snapshot {
        None => rsx! {
            document::Title { "Meus times · Ziken" }
            PageSkeleton {}
        },
        Some(Err(error)) if error.is_unauthorized() => rsx! {
            document::Title { "Meus times · Ziken" }
            ErrorState { title: "Entre para ver seus times".to_string(), description: Some("Faça login para montar e acompanhar seus times.".to_string()) }
        },
        Some(Err(error)) => rsx! {
            document::Title { "Meus times · Ziken" }
            ErrorState { status: (error.status != 0).then_some(error.status), title: "Não foi possível carregar seus times".to_string(), description: Some(error.message) }
        },
        Some(Ok(data)) => {
            let teams = data.teams;
            let meta = format!("{} {}", teams.len(), if teams.len() == 1 { "TIME" } else { "TIMES" });
            rsx! {
                document::Title { "Meus times · Ziken" }
                PokedexPage {
                    title: "TIMES".to_string(),
                    kicker: "FICHAS DE TREINADOR · FORMATO E EVS".to_string(),
                    meta: Some(meta),
                    div { class: "dex-spread",
                        p { class: "dex-section-sub", style: "margin: 0; max-width: 62ch",
                            "Monte até seis Pokémon, registre moves, item, natureza e EVs, e valide o conjunto contra as regras do formato."
                        }
                        Link { to: "/times/novo", class: "dex-btn dex-btn-a",
                            span { class: "dex-face", "A" }
                            "NOVO TIME"
                        }
                    }

                    if !teams.is_empty() {
                        div { class: "dex-panel", style: "margin-top: 12px",
                            div { class: "dex-list",
                                for team in teams {
                                    article { key: "{team.id}", class: "dex-row",
                                        div { style: "min-width: 0",
                                            p { class: "dex-meta",
                                                {team.format.clone()}
                                                " · {team.slot_count} POKÉMON · ATUALIZADO EM "
                                                {format_date(&team.updated_at).unwrap_or_default()}
                                            }
                                            h2 { class: "dex-row-title", style: "margin-top: 2px", {team.name.clone()} }
                                        }
                                        div { class: "dex-row-actions",
                                            Link { to: format!("/times/{}", team.id), class: "dex-btn", "ABRIR" }
                                            Link { to: format!("/times/{}/editar", team.id), class: "dex-btn", "EDITAR" }
                                            a { href: format!("/times/publico/{}", team.public_token), class: "dex-btn", "LINK PÚBLICO" }
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        div { class: "dex-empty-box", style: "margin-top: 12px",
                            p { class: "dex-empty-box-title", "NENHUM TIME CRIADO" }
                            p { "Crie sua primeira ficha para comparar o time com o meta competitivo." }
                            div { class: "dex-inline", style: "margin-top: 8px",
                                Link { to: "/times/novo", class: "dex-btn dex-btn-a",
                                    span { class: "dex-face", "A" }
                                    "CRIAR TIME"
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
pub fn TeamShow(team: i64) -> Element {
    let mut state = use_app_state();
    let navigator = use_navigator();
    let resource = use_resource(use_reactive!(|(team)| async move {
        api::get::<TeamShowData>(&format!("/api/teams/{team}")).await
    }));
    let mut deleting = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let snapshot = resource.read().clone();

    let public_url = match &snapshot {
        Some(Ok(data)) => api::absolute_url(&format!("/times/publico/{}", data.team.public_token)),
        _ => String::new(),
    };

    let delete_team = move |_| {
        if deleting() {
            return;
        }
        deleting.set(true);
        error.set(None);
        spawn(async move {
            match api::delete::<MutationResponse>(&format!("/api/teams/{team}")).await {
                Ok(response) => {
                    if let Some(status) = response.status {
                        state.flash.set(Some(status));
                    }
                    navigator.push(response.redirect.unwrap_or_else(|| "/times".to_string()));
                }
                Err(failure) => error.set(Some(failure.message)),
            }
            deleting.set(false);
        });
    };

    match snapshot {
        None => rsx! {
            document::Title { "Time · Ziken" }
            PageSkeleton {}
        },
        Some(Err(failure)) => rsx! {
            document::Title { "Time · Ziken" }
            ErrorState {
                status: (failure.status != 0).then_some(failure.status),
                title: if failure.is_not_found() { "Time não encontrado".to_string() } else { "Não foi possível carregar o time".to_string() },
                description: Some(failure.message),
            }
        },
        Some(Ok(data)) => {
            let team = data.team;
            let title = format!("{} · Times", team.name);
            let page_title = team.name.to_uppercase();
            let kicker = "FICHA DE TIME · SOMENTE LEITURA NO LINK".to_string();
            let meta = team.format.clone();

            rsx! {
                document::Title { "{title}" }
                PokedexPage {
                    title: page_title,
                    kicker,
                    meta: Some(meta),
                    PokedexBack { href: "/times".to_string(), "Voltar para as fichas" }

                    div { class: "dex-panel",
                        div { class: "dex-hero-line",
                            span { class: "dex-sprite-frame",
                                PokedexSprite {
                                    id: None::<i64>,
                                    name: team.name.clone(),
                                    class: "dex-sprite".to_string(),
                                }
                            }
                            div { style: "min-width: 0",
                                p { class: "dex-meta", "{team.format} · {team.slots.len()} SLOTS" }
                                h1 { class: "dex-section-title", style: "font-size: 16px; margin-top: 2px", {team.name.clone()} }
                            }
                        }

                        StatusBanner { message: error() }

                        div { class: "dex-inline", style: "margin-top: 10px",
                            Link { to: format!("/times/{}/analise", team.id), class: "dex-btn dex-btn-a",
                                span { class: "dex-face", "A" }
                                "ANALISAR"
                            }
                            Link { to: format!("/times/{}/editar", team.id), class: "dex-btn", "EDITAR" }
                            button {
                                r#type: "button",
                                disabled: deleting(),
                                onclick: delete_team,
                                class: "dex-btn dex-btn-danger",
                                if deleting() { "EXCLUINDO..." } else { "EXCLUIR" }
                            }
                        }

                        div { class: "dex-note", style: "margin-top: 10px",
                            p { class: "dex-meta", "LINK PÚBLICO · SOMENTE LEITURA" }
                            a { href: "{public_url}", class: "dex-link", style: "display: block; margin-top: 3px", {public_url.clone()} }
                            p { style: "margin: 3px 0 0", "Sem dados da conta." }
                        }
                    }

                    div { style: "margin-top: 12px",
                        TeamSlots { slots: team.slots.clone() }
                    }
                }
            }
        }
    }
}

#[component]
pub fn PublicTeam(token: String) -> Element {
    let resource = use_resource(use_reactive!(|(token)| async move {
        let encoded = urlencoding::encode(&token);
        api::get::<PublicTeamData>(&format!("/api/times/publico/{encoded}")).await
    }));
    let snapshot = resource.read().clone();

    match snapshot {
        None => rsx! {
            document::Title { "Time compartilhado · Ziken" }
            PageSkeleton {}
        },
        Some(Err(failure)) => rsx! {
            document::Title { "Time compartilhado · Ziken" }
            ErrorState {
                status: (failure.status != 0).then_some(failure.status),
                title: if failure.is_not_found() { "Time não encontrado".to_string() } else { "Não foi possível carregar o time".to_string() },
                description: Some(failure.message),
            }
        },
        Some(Ok(data)) => {
            let team = data.team;
            let title = format!("{} · Time compartilhado", team.name);
            let page_title = team.name.to_uppercase();
            let meta = team.format.clone();

            rsx! {
                document::Title { "{title}" }
                PokedexPage {
                    title: page_title,
                    kicker: "TIME COMPARTILHADO · SOMENTE LEITURA".to_string(),
                    meta: Some(meta),
                    div { class: "dex-panel",
                        p { class: "dex-section-sub", style: "margin: 0",
                            "Esta ficha foi compartilhada sem dados da conta. Para criar e editar o seu time, entre na sua conta."
                        }
                    }

                    div { style: "margin-top: 12px",
                        TeamSlots { slots: team.slots }
                    }

                    div { class: "dex-inline", style: "margin-top: 14px",
                        Link { to: "/times", class: "dex-btn dex-btn-a",
                            span { class: "dex-face", "A" }
                            "VER MEUS TIMES"
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
struct TeamPayloadSlot {
    species: String,
    ability: String,
    item: String,
    nature: String,
    moves: Vec<String>,
    evs: Spread,
    ivs: Spread,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
struct TeamPayload {
    name: String,
    format: String,
    slots: Vec<TeamPayloadSlot>,
}

#[derive(Clone, Debug, PartialEq)]
struct FormSlot {
    species: String,
    ability: String,
    item: String,
    nature: String,
    moves: Vec<String>,
    evs: Spread,
    ivs: Spread,
}

impl FormSlot {
    fn blank() -> Self {
        Self {
            species: String::new(),
            ability: String::new(),
            item: String::new(),
            nature: String::new(),
            moves: vec![String::new(), String::new(), String::new(), String::new()],
            evs: Spread::zero(),
            ivs: Spread::max_ivs(),
        }
    }

    fn from_view(slot: &TeamSlot) -> Self {
        let mut moves = slot.moves.clone();
        moves.resize(4, String::new());
        Self {
            species: slot.species.clone(),
            ability: slot.ability.clone(),
            item: slot.item.clone(),
            nature: slot.nature.clone(),
            moves,
            evs: slot.evs.clone(),
            ivs: slot.ivs.clone(),
        }
    }

    fn payload(&self) -> TeamPayloadSlot {
        TeamPayloadSlot {
            species: self.species.clone(),
            ability: self.ability.clone(),
            item: self.item.clone(),
            nature: self.nature.clone(),
            moves: self
                .moves
                .iter()
                .filter(|value| !value.trim().is_empty())
                .cloned()
                .collect(),
            evs: self.evs.clone(),
            ivs: self.ivs.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct FormState {
    name: String,
    format: String,
    slots: Vec<FormSlot>,
}

impl FormState {
    fn new(options: &TeamOptions, team: Option<&TeamView>) -> Self {
        match team {
            Some(team) if !team.slots.is_empty() => Self {
                name: team.name.clone(),
                format: team.format.clone(),
                slots: team.slots.iter().map(FormSlot::from_view).collect(),
            },
            _ => Self {
                name: team.map(|team| team.name.clone()).unwrap_or_default(),
                format: team
                    .map(|team| team.format.clone())
                    .or_else(|| options.formats.first().cloned())
                    .unwrap_or_default(),
                slots: vec![FormSlot::blank()],
            },
        }
    }

    fn payload(&self) -> TeamPayload {
        TeamPayload {
            name: self.name.clone(),
            format: self.format.clone(),
            slots: self.slots.iter().map(FormSlot::payload).collect(),
        }
    }
}

#[component]
pub fn TeamNew() -> Element {
    rsx! { TeamFormPage { team_id: None } }
}

#[component]
pub fn TeamEdit(team: i64) -> Element {
    rsx! { TeamFormPage { team_id: Some(team) } }
}

#[component]
fn TeamFormPage(team_id: Option<i64>) -> Element {
    let resource = use_resource(use_reactive!(|(team_id)| async move {
        let path = match team_id {
            Some(id) => format!("/api/teams/{id}/edit"),
            None => "/api/teams/new".to_string(),
        };
        api::get::<TeamFormData>(&path).await
    }));
    let snapshot = resource.read().clone();

    match snapshot {
        None => rsx! {
            document::Title { "Time · Ziken" }
            PageSkeleton {}
        },
        Some(Err(error)) => rsx! {
            document::Title { "Time · Ziken" }
            ErrorState {
                status: (error.status != 0).then_some(error.status),
                title: "Não foi possível carregar o formulário".to_string(),
                description: Some(error.message),
            }
        },
        Some(Ok(data)) => {
            let initial = FormState::new(&data.options, data.team.as_ref());
            let team_name = data.team.as_ref().map(|team| team.name.clone());
            let team_format = data.team.as_ref().map(|team| team.format.clone());
            rsx! {
                TeamFormEditor {
                    key: "{team_id:?}",
                    team_id,
                    options: data.options,
                    initial,
                    team_name,
                    team_format,
                }
            }
        }
    }
}

#[component]
fn TeamFormEditor(
    team_id: Option<i64>,
    options: TeamOptions,
    initial: FormState,
    team_name: Option<String>,
    team_format: Option<String>,
) -> Element {
    let mut state = use_app_state();
    let navigator = use_navigator();
    let mut form = use_signal(|| initial);
    let mut errors = use_signal(BTreeMap::<String, String>::new);
    let mut message = use_signal(String::new);
    let mut processing = use_signal(|| false);
    let page_title = if team_id.is_some() {
        "EDITAR TIME".to_string()
    } else {
        "NOVO TIME".to_string()
    };
    let _ = team_name;
    let meta = team_format.unwrap_or_else(|| "NOVO".to_string());
    let error_values: Vec<String> = errors().values().cloned().collect();

    let submit = move |event: FormEvent| {
        event.prevent_default();
        if processing() {
            return;
        }
        processing.set(true);
        errors.set(BTreeMap::new());
        message.set(String::new());
        let payload = form().payload();
        spawn(async move {
            let result = match team_id {
                Some(id) => api::put::<MutationResponse, _>(&format!("/api/teams/{id}"), &payload).await,
                None => api::post::<MutationResponse, _>("/api/teams", &payload).await,
            };
            match result {
                Ok(response) => {
                    if let Some(status) = response.status {
                        state.flash.set(Some(status));
                    }
                    navigator.push(response.redirect.unwrap_or_else(|| "/times".to_string()));
                }
                Err(failure) => {
                    let has_errors = !failure.errors.is_empty();
                    let message_text = failure.message;
                    if has_errors {
                        errors.set(failure.errors.into_iter().collect());
                    }
                    if !message_text.is_empty() && (!has_errors || failure.status == 0) {
                        message.set(message_text);
                    }
                }
            }
            processing.set(false);
        });
    };

    rsx! {
        document::Title { "{page_title} · Ziken" }
        PokedexPage {
            title: page_title.clone(),
            kicker: "FICHA DE TIME · MOVES, EVS E IVS".to_string(),
            meta: Some(meta),
            PokedexBack { href: "/times".to_string(), "Voltar para as fichas" }

            p { class: "dex-section-sub", style: "margin: 0 0 10px",
                "Até seis Pokémon, quatro moves por slot e 508 EVs no total por Pokémon. O formato define os limites e banimentos."
            }

            if !message().is_empty() {
                p { class: "note mt-4 text-sm", {message()} }
            }
            if !error_values.is_empty() {
                p { role: "alert", class: "note mt-4 border-margin bg-margin/5 text-sm dex-error",
                    "Revise os campos destacados antes de salvar."
                }
            }

            form { class: "mt-5 space-y-5", onsubmit: submit,
                section { class: "dex-panel",
                    h2 { class: "dex-section-title text-2xl leading-none", "Identificação" }
                    div { class: "mt-3 grid gap-4 sm:grid-cols-2",
                        label { class: "block",
                            span { class: "dex-meta", "Nome do time" }
                            FocusInput {
                                value: "{form().name}",
                                placeholder: "Meu time",
                                required: true,
                                oninput: move |event: FormEvent| {
                                    let mut current = form();
                                    current.name = event.value();
                                    form.set(current);
                                },
                                class: "dex-input mt-1",
                            }
                            if let Some(error) = errors().get("name") {
                                span { class: "mt-1 block text-xs dex-error", role: "alert", {error.clone()} }
                            }
                        }
                        label { class: "block",
                            span { class: "dex-meta", "Formato" }
                            select {
                                value: "{form().format}",
                                onchange: move |event| {
                                    let mut current = form();
                                    current.format = event.value();
                                    form.set(current);
                                },
                                class: "dex-input mt-1",
                                required: true,
                                option { value: "", "Selecione" }
                                for format in options.formats.iter() {
                                    option { key: "{format}", value: "{format}", {format.clone()} }
                                }
                            }
                            if let Some(error) = errors().get("format") {
                                span { class: "mt-1 block text-xs dex-error", role: "alert", {error.clone()} }
                            }
                        }
                    }
                }

                div { class: "space-y-5",
                    for (index, slot) in form().slots.iter().enumerate() {
                        {
                            let sprite_id = options
                                .pokemon
                                .iter()
                                .find(|pokemon| pokemon.name.eq_ignore_ascii_case(slot.species.trim()))
                                .map(|pokemon| pokemon.id);
                            let species_label = if slot.species.trim().is_empty() {
                                "Espécime vazio".to_string()
                            } else {
                                title_case(&slot.species)
                            };
                            rsx! {
                                section { key: "{index}", class: "dex-panel",
                                    div { class: "flex items-start justify-between gap-3 border-b border-rule pb-3",
                                        div { class: "flex items-center gap-3",
                                            PokemonSprite {
                                                id: sprite_id,
                                                name: if slot.species.trim().is_empty() { "desconhecido".to_string() } else { slot.species.clone() },
                                                class: "h-12 w-12".to_string(),
                                                image_class: "h-11 w-11".to_string(),
                                            }
                                            div {
                                                p { class: "dex-meta", "Slot {index + 1}" }
                                                h2 { class: "dex-section-title text-2xl leading-none", {species_label} }
                                            }
                                        }
                                        if form().slots.len() > 1 {
                                            button {
                                                r#type: "button",
                                                onclick: move |_| {
                                                    let mut current = form();
                                                    current.slots.remove(index);
                                                    form.set(current);
                                                },
                                                class: "dex-btn dex-btn-danger px-2 text-xs",
                                                "Remover"
                                            }
                                        }
                                    }

                                    div { class: "mt-3 grid gap-3 sm:grid-cols-2 lg:grid-cols-4",
                                        {field_input("Pokémon", &slot.species, "pokemon-options", "pikachu", move |value| patch_slot(form, index, |slot| slot.species = value), errors().get(&format!("slots.{index}.species")).cloned())}
                                        {field_input("Habilidade", &slot.ability, "ability-options", "", move |value| patch_slot(form, index, |slot| slot.ability = value), errors().get(&format!("slots.{index}.ability")).cloned())}
                                        {field_input("Item", &slot.item, "item-options", "", move |value| patch_slot(form, index, |slot| slot.item = value), errors().get(&format!("slots.{index}.item")).cloned())}
                                        {field_input("Natureza", &slot.nature, "nature-options", "", move |value| patch_slot(form, index, |slot| slot.nature = value), errors().get(&format!("slots.{index}.nature")).cloned())}
                                    }

                                    div { class: "mt-3",
                                        p { class: "dex-meta", "Moves (até 4)" }
                                        div { class: "mt-1 grid gap-2 sm:grid-cols-2 lg:grid-cols-4",
                                            for move_index in 0..4 {
                                                FocusInput {
                                                    key: "{move_index}",
                                                    list: "move-options",
                                                    value: "{slot.moves.get(move_index).cloned().unwrap_or_default()}",
                                                    placeholder: if move_index == 0 { "Move obrigatório" } else { "Opcional" },
                                                    class: "dex-input text-sm",
                                                    oninput: move |event: FormEvent| {
                                                        let value = event.value();
                                                        patch_slot(form, index, |slot| {
                                                            if slot.moves.len() < 4 {
                                                                slot.moves.resize(4, String::new());
                                                            }
                                                            slot.moves[move_index] = value;
                                                        });
                                                    },
                                                }
                                            }
                                        }
                                        if let Some(error) = errors().get(&format!("slots.{index}.moves")) {
                                            span { class: "mt-1 block text-xs dex-error", role: "alert", {error.clone()} }
                                        }
                                    }

                                    div { class: "mt-3 grid gap-4 lg:grid-cols-2",
                                        div {
                                            p { class: "dex-meta", "EVs (0–252, total 508)" }
                                            div { class: "mt-1 grid grid-cols-3 gap-2",
                                                for stat in ["hp", "atk", "def", "spa", "spd", "spe"] {
                                                    label { key: "{stat}", class: "block",
                                                        span { class: "font-mono text-[0.55rem] uppercase", {stat} }
                                                        FocusInput {
                                                            r#type: "number",
                                                            min: "0",
                                                            max: "252",
                                                            value: "{slot.evs.get(stat)}",
                                                            oninput: move |event: FormEvent| {
                                                                let value = event.value().parse::<i32>().unwrap_or(0).clamp(0, 252);
                                                                patch_slot(form, index, |slot| slot.evs.set(stat, value));
                                                            },
                                                            class: "dex-input mt-0.5 text-sm",
                                                        }
                                                    }
                                                }
                                            }
                                            if let Some(error) = errors().get(&format!("slots.{index}.evs")) {
                                                span { class: "mt-1 block text-xs dex-error", role: "alert", {error.clone()} }
                                            }
                                        }
                                        div {
                                            p { class: "dex-meta", "IVs (0–31)" }
                                            div { class: "mt-1 grid grid-cols-3 gap-2",
                                                for stat in ["hp", "atk", "def", "spa", "spd", "spe"] {
                                                    label { key: "{stat}", class: "block",
                                                        span { class: "font-mono text-[0.55rem] uppercase", {stat} }
                                                        FocusInput {
                                                            r#type: "number",
                                                            min: "0",
                                                            max: "31",
                                                            value: "{slot.ivs.get(stat)}",
                                                            oninput: move |event: FormEvent| {
                                                                let value = event.value().parse::<i32>().unwrap_or(0).clamp(0, 31);
                                                                patch_slot(form, index, |slot| slot.ivs.set(stat, value));
                                                            },
                                                            class: "dex-input mt-0.5 text-sm",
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
                }

                div { class: "flex flex-wrap items-center justify-between gap-3 border-t-2 border-ink pt-4",
                    button {
                        r#type: "button",
                        disabled: form().slots.len() >= 6,
                        onclick: move |_| {
                            let mut current = form();
                            if current.slots.len() < 6 {
                                current.slots.push(FormSlot::blank());
                                form.set(current);
                            }
                        },
                        class: "dex-btn",
                        "Adicionar Pokémon"
                    }
                    button {
                        r#type: "submit",
                        disabled: processing(),
                        class: "dex-btn dex-btn-a",
                        if processing() { "Salvando..." } else if team_id.is_some() { "Salvar alterações" } else { "Criar time" }
                    }
                }
            }

            datalist { id: "pokemon-options",
                for item in options.pokemon.iter() {
                    option { key: "{item.id}", value: "{item.name}" }
                }
            }
            datalist { id: "move-options",
                for item in options.moves.iter() {
                    option { key: "{item}", value: "{item}" }
                }
            }
            datalist { id: "item-options",
                for item in options.items.iter() {
                    option { key: "{item}", value: "{item}" }
                }
            }
            datalist { id: "ability-options",
                for item in options.abilities.iter() {
                    option { key: "{item}", value: "{item}" }
                }
            }
            datalist { id: "nature-options",
                for item in options.natures.iter() {
                    option { key: "{item}", value: "{item}" }
                }
            }
        }
    }
}

fn patch_slot(mut form: Signal<FormState>, index: usize, update: impl FnOnce(&mut FormSlot)) {
    let mut current = form();
    if let Some(slot) = current.slots.get_mut(index) {
        update(slot);
        form.set(current);
    }
}

fn field_input(
    label: &'static str,
    value: &str,
    list: &'static str,
    placeholder: &'static str,
    on_input: impl Fn(String) + 'static,
    error: Option<String>,
) -> Element {
    rsx! {
        label { class: "block",
            span { class: "dex-meta", {label} }
            FocusInput {
                list,
                value: "{value}",
                placeholder,
                required: true,
                class: "dex-input mt-1 text-sm",
                oninput: move |event: FormEvent| on_input(event.value()),
            }
            if let Some(error) = error {
                span { class: "mt-1 block text-xs dex-error", role: "alert", {error} }
            }
        }
    }
}

#[component]
pub fn TeamAnalysis(team: i64) -> Element {
    let resource = use_resource(use_reactive!(|(team)| async move {
        api::get::<TeamAnalysisData>(&format!("/api/teams/{team}/analysis")).await
    }));
    let snapshot = resource.read().clone();

    match snapshot {
        None => rsx! {
            document::Title { "Análise do time · Ziken" }
            PageSkeleton {}
        },
        Some(Err(error)) => rsx! {
            document::Title { "Análise do time · Ziken" }
            ErrorState {
                status: (error.status != 0).then_some(error.status),
                title: if error.is_not_found() { "Time não encontrado".to_string() } else { "Não foi possível analisar o time".to_string() },
                description: Some(error.message),
            }
        },
        Some(Ok(data)) => {
            let initial_slot = data.team.slots.first().map(|slot| slot.slot).unwrap_or(0);
            let initial_move = data
                .team
                .slots
                .first()
                .and_then(|slot| slot.moves.first().cloned())
                .unwrap_or_default();
            let initial_defender = data
                .pokemon
                .first()
                .map(|pokemon| pokemon.name.clone())
                .unwrap_or_default();
            rsx! {
                TeamAnalysisView {
                    key: "{team}",
                    team_id: team,
                    team: data.team,
                    analysis: data.analysis,
                    pokemon: data.pokemon,
                    initial_result: data.result,
                    initial_slot,
                    initial_move,
                    initial_defender,
                }
            }
        }
    }
}

#[component]
fn TeamAnalysisView(
    team_id: i64,
    team: TeamView,
    analysis: crate::types::TeamAnalysis,
    pokemon: Vec<PokemonOption>,
    initial_result: Option<DamageResult>,
    initial_slot: i32,
    initial_move: String,
    initial_defender: String,
) -> Element {
    let mut slot_value = use_signal(|| initial_slot);
    let mut move_value = use_signal(|| initial_move);
    let mut defender_value = use_signal(|| initial_defender);
    let mut weather_value = use_signal(|| "none".to_string());
    let mut terrain_value = use_signal(|| "none".to_string());
    let mut critical_value = use_signal(|| false);
    let mut result = use_signal(|| initial_result);
    let mut errors = use_signal(BTreeMap::<String, String>::new);
    let mut form_error = use_signal(String::new);
    let mut processing = use_signal(|| false);
    let title = format!("{} · Análise", team.name);
    let selected_slot = team.slots.iter().find(|slot| slot.slot == slot_value()).cloned();
    let available_moves = selected_slot
        .as_ref()
        .map(|slot| slot.moves.clone())
        .unwrap_or_default();

    let submit = move |event: FormEvent| {
        event.prevent_default();
        if processing() {
            return;
        }
        processing.set(true);
        errors.set(BTreeMap::new());
        form_error.set(String::new());
        let body = json!({
            "slot": slot_value(),
            "move_name": move_value(),
            "defender": defender_value(),
            "weather": weather_value(),
            "terrain": terrain_value(),
            "critical": critical_value(),
        });
        spawn(async move {
            match api::post::<TeamAnalysisData, _>(&format!("/api/teams/{team_id}/analysis"), &body).await {
                Ok(data) => result.set(data.result),
                Err(failure) => {
                    if !failure.errors.is_empty() {
                        errors.set(failure.errors.into_iter().collect());
                    }
                    if !failure.message.is_empty() {
                        form_error.set(failure.message);
                    }
                }
            }
            processing.set(false);
        });
    };

    let page_title = team.name.to_uppercase();
    let meta = team.format.clone();

    rsx! {
        document::Title { "{title}" }
        PokedexPage {
            title: page_title,
            kicker: "ANÁLISE DE CAMPO · TIME".to_string(),
            meta: Some(meta),
            PokedexBack { href: format!("/times/{team_id}"), "Voltar para a ficha do time" }

            p { class: "dex-section-sub", style: "margin: 0 0 10px",
                "Fraquezas, resistências, cobertura, velocidade e um cálculo determinístico de dano. Sem RNG."
            }

            section { class: "mt-6 grid gap-4 md:grid-cols-2", aria_label: "Análise por espécime",
                for slot in analysis.slots.iter() {
                    article { key: "{slot.slot}", class: "dex-panel",
                        div { class: "flex items-start gap-3 border-b border-rule pb-2",
                            PokemonSprite {
                                id: slot.pokemon_id,
                                name: slot.species.clone(),
                                class: "h-14 w-14".to_string(),
                                image_class: "h-12 w-12".to_string(),
                            }
                            div { class: "min-w-0 flex-1",
                                h2 { class: "dex-section-title truncate text-2xl leading-none",
                                    {title_case(&slot.species)}
                                }
                                p { class: "dex-meta", "{slot.speed} Spe" }
                            }
                        }
                        div { class: "mt-2",
                            {type_list(&slot.types, "border-ink/40 text-ink")}
                        }
                        div { class: "mt-3 space-y-3 text-sm",
                            div {
                                p { class: "dex-meta", "Fraquezas" }
                                div { class: "mt-1",
                                    {type_list(&slot.weaknesses, "border-margin/40 text-margin")}
                                }
                            }
                            div {
                                p { class: "dex-meta", "Resistências" }
                                div { class: "mt-1",
                                    {type_list(&slot.resistances, "border-ink/30 text-ink-soft")}
                                }
                            }
                            div {
                                p { class: "dex-meta", "Imunidades" }
                                div { class: "mt-1",
                                    {type_list(&slot.immunities, "border-rule text-ink-faint")}
                                }
                            }
                            div {
                                p { class: "dex-meta", "Cobertura ofensiva" }
                                div { class: "mt-1",
                                    {type_list(&slot.offensive_coverage, "border-combusken/50 text-combusken-ink")}
                                }
                            }
                        }
                    }
                }
            }

            section { class: "mt-6 grid gap-5 md:grid-cols-2",
                div {
                    h2 { class: "dex-section-title text-3xl leading-none", "Velocidade" }
                    ol { class: "mt-2 border-t border-rule",
                        for (index, tier) in analysis.speed_tiers.iter().enumerate() {
                            li { key: "{tier.species}", class: "flex items-center gap-2 border-b border-rule py-1.5 text-sm",
                                span { class: "font-mono text-xs text-ink-faint", "{index + 1}." }
                                PokemonSprite {
                                    id: tier.pokemon_id,
                                    name: tier.species.clone(),
                                    class: "h-8 w-8".to_string(),
                                    image_class: "h-7 w-7".to_string(),
                                }
                                span { class: "flex-1", {title_case(&tier.species)} }
                                span { class: "font-mono font-semibold tabular-nums", "{tier.speed}" }
                            }
                        }
                    }
                }
                div {
                    h2 { class: "dex-section-title text-3xl leading-none", "Cobertura do time" }
                    div { class: "mt-2 border-t border-rule pt-2",
                        {type_list(&analysis.coverage, "border-combusken/50 text-combusken-ink")}
                    }
                }
            }

            section { class: "mt-8",
                h2 { class: "dex-section-title text-3xl leading-none", "Calculadora de dano" }
                p { class: "mt-1 text-sm text-ink-soft", "Determinística, sem RNG. Usa nível 100 e stats do time." }

                form { class: "mt-3 grid gap-3 sm:grid-cols-2 lg:grid-cols-3", onsubmit: submit,
                    label { class: "block",
                        span { class: "dex-meta", "Atacante" }
                        select {
                            value: "{slot_value()}",
                            onchange: move |event| {
                                let next = event.value().parse::<i32>().unwrap_or(0);
                                slot_value.set(next);
                                if let Some(slot) = team.slots.iter().find(|slot| slot.slot == next)
                                    && let Some(first_move) = slot.moves.first() {
                                        move_value.set(first_move.clone());
                                    }
                            },
                            class: "dex-input mt-1 text-sm",
                            for slot in team.slots.iter() {
                                option { key: "{slot.slot}", value: "{slot.slot}", {slot.species.clone()} }
                            }
                        }
                    }
                    label { class: "block",
                        span { class: "dex-meta", "Move" }
                        select {
                            value: "{move_value()}",
                            onchange: move |event| move_value.set(event.value()),
                            class: "dex-input mt-1 text-sm",
                            for item in available_moves {
                                option { key: "{item}", value: "{item}", {item.clone()} }
                            }
                        }
                    }
                    label { class: "block",
                        span { class: "dex-meta", "Defensor" }
                        select {
                            value: "{defender_value()}",
                            onchange: move |event| defender_value.set(event.value()),
                            class: "dex-input mt-1 text-sm",
                            for item in pokemon.iter() {
                                option { key: "{item.id}", value: "{item.name}", {item.name.clone()} }
                            }
                        }
                    }
                    label { class: "block",
                        span { class: "dex-meta", "Clima" }
                        select {
                            value: "{weather_value()}",
                            onchange: move |event| weather_value.set(event.value()),
                            class: "dex-input mt-1 text-sm",
                            option { value: "none", "Nenhum" }
                            option { value: "sun", "Sol" }
                            option { value: "rain", "Chuva" }
                            option { value: "sand", "Areia" }
                            option { value: "snow", "Neve" }
                        }
                    }
                    label { class: "block",
                        span { class: "dex-meta", "Terreno" }
                        select {
                            value: "{terrain_value()}",
                            onchange: move |event| terrain_value.set(event.value()),
                            class: "dex-input mt-1 text-sm",
                            option { value: "none", "Nenhum" }
                            option { value: "electric", "Elétrico" }
                            option { value: "grassy", "Grama" }
                            option { value: "psychic", "Psíquico" }
                            option { value: "misty", "Névoa" }
                        }
                    }
                    label { class: "flex items-end gap-2 pb-2 text-sm",
                        input {
                            r#type: "checkbox",
                            checked: critical_value(),
                            onchange: move |event| critical_value.set(event.checked()),
                            class: "h-4 w-4 accent-combusken",
                        }
                        "Crítico"
                    }
                    button { r#type: "submit", disabled: processing(), class: "dex-btn dex-btn-a",
                        if processing() { "Calculando..." } else { "Calcular dano" }
                    }
                }

                if !form_error().is_empty() {
                    p { class: "mt-3 text-xs dex-error", role: "alert", {form_error()} }
                }
                if let Some(result) = result() {
                    div { class: "note mt-4",
                        p { class: "dex-meta", "Resultado" }
                        p { class: "mt-1 dex-section-title text-2xl leading-tight",
                            "{result.attacker} · {result.move_name} → {result.defender}"
                        }
                        p { class: "mt-1 font-mono text-xl font-semibold tabular-nums",
                            "{result.damage_min}–{result.damage_max} de {result.defender_hp} HP ({result.percent_min:.1}–{result.percent_max:.1}%)"
                        }
                        p { class: if result.ko { "mt-1 text-sm font-semibold text-margin" } else { "mt-1 text-sm font-semibold text-ink-soft" },
                            if result.ko { "KO garantido na faixa máxima" } else { "Não garante KO" }
                        }
                        p { class: "mt-1 text-xs text-ink-soft", {damage_meta(&result)} }
                        if !result.notes.is_empty() {
                            ul { class: "mt-2 space-y-1 text-xs text-ink-soft",
                                for note in result.notes.iter() {
                                    li { "· {note}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn damage_meta(result: &DamageResult) -> String {
    let category = if result.category == "physical" {
        "Físico"
    } else {
        "Especial"
    };
    format!(
        "{} · {} · {} BP · efetividade {}x · STAB {}x",
        crate::format::type_label(&result.move_type),
        category,
        result.power,
        result.effectiveness,
        result.stab
    )
}

fn type_list(types: &[String], tone: &'static str) -> Element {
    if types.is_empty() {
        return rsx! { span { class: "text-xs text-ink-faint", "Nenhum" } };
    }

    rsx! {
        div { class: "flex flex-wrap gap-x-3 gap-y-1",
            for kind in types.iter() {
                span {
                    key: "{kind}",
                    class: format!("border-b pb-0.5 text-xs font-semibold {tone}"),
                    {crate::format::type_label(kind)}
                }
            }
        }
    }
}
