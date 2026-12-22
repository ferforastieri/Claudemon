use dioxus::prelude::*;

use crate::api;
use crate::components::icons::{CardsIcon, ChartIcon, PlusIcon, TeamIcon, TmIcon};
use crate::components::sprite::brand_pixel;
use crate::components::{ErrorState, PageSkeleton, PokedexChat};
use crate::format::{format_date, format_money, plain_text};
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
            document::Title { "Chat · Claudemon" }
            PageSkeleton {}
        },
        Some(Err(error)) => rsx! {
            document::Title { "Chat · Claudemon" }
            ErrorState {
                status: (error.status != 0).then_some(error.status),
                title: "Não foi possível carregar o terminal".to_string(),
                description: Some(error.message),
            }
        },
        Some(Ok(data)) => {
            let current_id = conversation.or_else(|| data.chat.as_ref().map(|chat| chat.conversation_id));
            let cards = data.trending_cards.iter().take(6).cloned().collect::<Vec<_>>();
            let teams = data.trending_teams.iter().take(3).cloned().collect::<Vec<_>>();
            let news = data.latest_news.clone();
            let has_conversations = !data.conversations.is_empty();

            rsx! {
                document::Title { "Chat · Claudemon" }
                div { class: "os-home",
                    aside { class: "os-chat-list", aria_label: "Conversas",
                        Link { to: "/", class: "os-new-chat", PlusIcon { class: "os-icon-sm" }, "Novo chat" }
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
                                                {title}
                                                small {
                                                    {count}
                                                    if let Some(when) = when { " · {when}" }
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
                        div { class: "os-chat-list-foot",
                            "Projeto de fã independente, sem vínculo com Nintendo, The Pokémon Company, Creatures Inc. ou Game Freak."
                        }
                    }

                    main { class: "os-chat-center",
                        PokedexChat {
                            chat: data.chat.clone(),
                            authenticated: data.authenticated,
                            conversation_id: current_id,
                        }
                    }

                    aside { class: "os-home-rail", aria_label: "Destaques",
                        section { class: "os-rail-section",
                            div { class: "os-rail-head",
                                h2 { CardsIcon { class: "os-icon-sm" } " Cartas em alta" }
                                Link { to: "/cartas", "Ver coleções →" }
                            }
                            if cards.is_empty() {
                                p { class: "os-conversation", "Nenhuma carta catalogada ainda." }
                            } else {
                                div { class: "os-trending-cards",
                                    for card in cards.iter() {
                                        {
                                            let href = format!("/cartas/{}", urlencoding::encode(&card.id));
                                            let price = format_money(card.price_usd, "USD")
                                                .or_else(|| format_money(card.price_eur, "EUR"))
                                                .unwrap_or_else(|| "—".to_string());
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
                                                    b { {price} }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        section { class: "os-rail-section",
                            div { class: "os-rail-head",
                                h2 { ChartIcon { class: "os-icon-sm" } " Times em alta" }
                                Link { to: "/competitivo", "Competitivo →" }
                            }
                            if teams.is_empty() {
                                p { class: "os-conversation", "Nenhum time público ainda." }
                            } else {
                                div { class: "os-trending-teams",
                                    for team in teams.iter() {
                                        {
                                            let href = format!("/times/publico/{}", urlencoding::encode(&team.public_token));
                                            rsx! {
                                                Link { key: "{team.id}", to: href, class: "os-trending-team",
                                                    span { class: "os-trending-team-icon", TeamIcon { class: "os-icon-sm" } }
                                                    div {
                                                        b { {team.name.clone()} }
                                                        small { {format!("{} · {} Pokémon", team.format, team.slot_count)} }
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
                                h2 { TmIcon { class: "os-icon-sm" } " Última notícia" }
                                Link { to: "/noticias", "Todas →" }
                            }
                            if let Some(article) = news {
                                {
                                    let href = format!("/noticias/{}", urlencoding::encode(&article.slug));
                                    let when = format_date(&article.published_at).unwrap_or_default();
                                    rsx! {
                                        Link { to: href, class: "os-news-card",
                                            small { {article.source_name.clone()} if !when.is_empty() { " · {when}" } }
                                            b { {article.title.clone()} }
                                            if let Some(summary) = plain_text(article.summary.as_deref()) {
                                                p { {summary} }
                                            }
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
