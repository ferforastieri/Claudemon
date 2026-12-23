use dioxus::prelude::*;

use crate::api;
use crate::components::sprite::brand_pixel;
use crate::components::{ErrorState, PageSkeleton, PokedexChat, PokedexSprite};
use crate::format::{format_competition_label, format_date, title_case};
use crate::types::HomeData;

fn conversation_title(title: &str) -> String {
    let text = title.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.chars().count() > 38 {
        let mut short = text.chars().take(38).collect::<String>();
        short.push('…');
        short
    } else {
        text
    }
}

#[component]
pub fn Home(#[props(default)] conversation: Option<i64>) -> Element {
    let resource = use_resource(use_reactive!(|(conversation)| async move {
        let path = match conversation {
            Some(id) => format!("/api/home?conversation={id}"),
            None => "/api/home".to_string(),
        };
        api::get::<HomeData>(&path).await
    }));
    let snapshot = resource.read().clone();

    match snapshot {
        None => rsx! {
            document::Title { "Chat · Ziken" }
            PageSkeleton {}
        },
        Some(Err(error)) => rsx! {
            document::Title { "Chat · Ziken" }
            ErrorState {
                status: (error.status != 0).then_some(error.status),
                title: "Não foi possível carregar o chat".to_string(),
                description: Some(error.message),
            }
        },
        Some(Ok(data)) => {
            let current_id = conversation.or_else(|| data.chat.as_ref().map(|chat| chat.conversation_id));
            let cards = data.trending_cards.iter().take(3).cloned().collect::<Vec<_>>();
            let teams = data.trending_teams.iter().take(2).cloned().collect::<Vec<_>>();
            let news = data.latest_news.clone();
            let has_conversations = !data.conversations.is_empty();

            rsx! {
                document::Title { "Chat · Ziken" }
                div { class: "os-home",
                    section { class: "os-chat-center", aria_label: "Chat",
                        PokedexChat {
                            key: "{current_id:?}",
                            chat: data.chat.clone(),
                            authenticated: data.authenticated,
                            conversation_id: current_id,
                        }
                    }

                    aside { class: "os-chat-list", aria_label: "Conversas",
                        Link { to: "/", class: "os-new-chat", img { src: asset!("/assets/brand/poke-ball.png"), alt: "", class: "os-icon" } "Nova conversa" }
                        p { class: "os-side-label", "Conversas" }
                        if has_conversations {
                            div { class: "os-conversations",
                                for item in data.conversations.iter() {
                                    {
                                        let is_current = current_id == Some(item.id);
                                        let class = if is_current { "os-conversation is-current" } else { "os-conversation" };
                                        let title = conversation_title(&item.title);
                                        let count = if item.message_count == 1 {
                                            "1 mensagem".to_string()
                                        } else {
                                            format!("{} mensagens", item.message_count)
                                        };
                                        let when = item.updated_at.as_deref().and_then(format_date);
                                        rsx! {
                                            Link {
                                                key: "{item.id}",
                                                to: format!("/?conversation={}", item.id),
                                                class: "{class}",
                                                img { src: asset!("/assets/brand/journal.png"), alt: "", class: "os-icon" }
                                                span { {title}
                                                small {
                                                    {count}
                                                    if let Some(when) = when { " · {when}" } }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            p { class: "os-conversation",
                                if data.authenticated {
                                    "Nenhuma conversa ainda."
                                } else {
                                    "Entre para guardar suas conversas."
                                }
                            }
                        }
                    }

                    aside { class: "os-home-rail", aria_label: "Destaques",
                        section { class: "os-rail-section",
                            div { class: "os-rail-head",
                                h2 { Link { to: "/cartas", "Cartas em alta" } }
                            }
                            if cards.is_empty() {
                                p { class: "os-conversation", "Nenhuma carta catalogada ainda." }
                            } else {
                                div { class: "os-trending-cards",
                                    for card in cards.iter() {
                                        {
                                            let href = format!("/cartas/{}", urlencoding::encode(&card.id));
                                            rsx! {
                                                Link { key: "{card.id}", to: href, class: "os-mini-card",
                                                    if let Some(image) = card.image.clone() {
                                                        img { src: "{image}", alt: "{card.name}", loading: "lazy", decoding: "async" }
                                                    } else {
                                                        span { class: "os-hover-fallback",
                                                            img { src: brand_pixel(257), alt: "" }
                                                        }
                                                    }
                                                    span { {card.name.clone()} }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        section { class: "os-rail-section",
                            div { class: "os-rail-head",
                                h2 { Link { to: "/competitivo", "Times em alta" } }
                            }
                            if teams.is_empty() {
                                p { class: "os-conversation", "Sem estatísticas de parceiros no momento." }
                            } else {
                                div { class: "os-trending-teams",
                                    for team in teams.iter() {
                                        {
                                            let href = format!("/competitivo/{}", team.usage_id);
                                            rsx! {
                                                Link { key: "{team.usage_id}", to: href, class: "os-trending-team",
                                                    div { class: "dex-spread", b { "Com {title_case(&team.name)}" } small { {format_competition_label(&team.format)} } }
                                                    div { class: "partners",
                                                        for member in team.members.iter() {
                                                            PokedexSprite { key: "{member}", id: Some(*member), name: format!("Pokémon nº {member}") }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        section { class: "os-rail-section",
                            div { class: "os-rail-head",
                                h2 { Link { to: "/noticias", "Notícias" } }
                            }
                            if let Some(article) = news {
                                {
                                    let href = format!("/noticias/{}", urlencoding::encode(&article.slug));
                                    let when = format_date(&article.published_at).unwrap_or_default();
                                    rsx! {
                                        Link { to: href, class: "os-news-card",
                                            small { {article.source_name.clone()} if !when.is_empty() { " · {when}" } }
                                            b { {article.title.clone()} }
                                        }
                                    }
                                }
                            } else {
                                p { class: "os-conversation", "Nenhuma notícia publicada ainda." }
                            }
                        }
                    }
                }
            }
        }
    }
}
