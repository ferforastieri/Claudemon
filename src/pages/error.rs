use dioxus::prelude::*;

use crate::components::ErrorState;

#[component]
pub fn NotFound(#[props(default)] segments: Vec<String>) -> Element {
    let _ = segments;
    rsx! {
        document::Title { "Página não encontrada · Claudemon" }
        ErrorState {
            status: Some(404),
            title: "Página não encontrada".to_string(),
            description: Some("O endereço que você tentou abrir não existe no Claudemon.".to_string()),
        }
    }
}
