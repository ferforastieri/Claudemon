use std::path::Path;

use laravel::head::{self, Head};
use laravel::prelude::*;
use laravel::view::View;

pub fn shell(title: &str, description: &str) -> View {
    head::merge(Head::new().title(title).description(description));
    let script = frontend_script();
    let csrf = laravel::session::csrf_token().unwrap_or_default();

    view(
        "app",
        data! {
            script => script,
            csrf => csrf,
        },
    )
}

fn frontend_script() -> String {
    let directory = Path::new("public/assets");
    let mut candidates = std::fs::read_dir(directory)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .filter_map(|entry| {
                    let name = entry.file_name().into_string().ok()?;
                    (name.ends_with(".js") && !name.ends_with(".map") && !name.starts_with('.')).then_some(name)
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    candidates.sort();

    match candidates.first() {
        Some(name) => format!("/assets/{name}"),
        None => "/assets/claudemon.js".to_string(),
    }
}

pub async fn home() -> View {
    shell(
        "Claudemon",
        "Pokédex, cartas, preços e estatísticas competitivas de Pokémon com fontes e curadoria.",
    )
}

pub async fn pokedex() -> View {
    shell(
        "Pokédex",
        "Explore Pokémon com tipos, imagens, habilidades e estatísticas.",
    )
}

pub async fn pokedex_show() -> View {
    shell("Pokémon · Pokédex", "Detalhes de um Pokémon na Pokédex.")
}

pub async fn cards() -> View {
    shell(
        "Cartas e preços",
        "Coleção de cartas Pokémon com preços de referência em USD e EUR.",
    )
}

pub async fn cards_show() -> View {
    shell(
        "Carta · TCG",
        "Detalhes, variantes, preços e histórico de uma carta Pokémon.",
    )
}

pub async fn search() -> View {
    shell(
        "Buscar",
        "Busca global por Pokémon, cartas, notícias e dados competitivos.",
    )
}

pub async fn news() -> View {
    shell("Notícias", "Notícias de Pokémon com fonte, data e curadoria.")
}

pub async fn news_show() -> View {
    shell(
        "Notícia",
        "Matéria publicada no Claudemon com link para a fonte original.",
    )
}

pub async fn competitive() -> View {
    shell(
        "Competitivo",
        "Uso competitivo por geração, formato, mês e rating, com dados do Smogon.",
    )
}

pub async fn competitive_show() -> View {
    shell("Competitivo", "Detalhes de uso competitivo de um Pokémon.")
}

#[laravel::auth::page(login)]
pub async fn login() -> View {
    shell("Entrar", "Acesse sua conta do Claudemon.")
}

pub async fn register() -> View {
    shell("Criar conta", "Crie sua conta no Claudemon.")
}

pub async fn forgot_password() -> View {
    shell(
        "Recuperar senha",
        "Solicite um link para redefinir sua senha no Claudemon.",
    )
}

#[laravel::auth::page(reset_password)]
pub async fn reset_password() -> View {
    shell("Redefinir senha", "Defina uma nova senha para sua conta do Claudemon.")
}

pub async fn profile() -> View {
    shell("Perfil", "Gerencie seus dados de acesso e a segurança da conta.")
}

pub async fn teams_index() -> View {
    shell("Meus times", "Times Pokémon montados e validados por formato.")
}

pub async fn teams_new() -> View {
    shell("Novo time", "Monte um time Pokémon com até seis integrantes.")
}

pub async fn teams_show() -> View {
    shell("Time", "Detalhes de um time Pokémon.")
}

pub async fn teams_edit() -> View {
    shell("Editar time", "Edite os integrantes e golpes de um time Pokémon.")
}

pub async fn teams_analysis() -> View {
    shell(
        "Análise do time",
        "Fraquezas, cobertura, velocidade e calculadora de dano.",
    )
}

pub async fn teams_public() -> View {
    shell(
        "Time compartilhado",
        "Time Pokémon compartilhado em modo somente leitura.",
    )
}

pub async fn admin_news_index() -> View {
    shell(
        "Administração de notícias",
        "Ingestão e moderação de notícias do Claudemon.",
    )
}

pub async fn admin_news_show() -> View {
    shell("Revisão de notícia", "Publique ou rejeite uma notícia do Claudemon.")
}
