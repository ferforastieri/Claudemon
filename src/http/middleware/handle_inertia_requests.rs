use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::models::User;
use crate::services::ai_chat;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let (chat, authenticated) = match request.user::<User>().await? {
            Some(user) => {
                let chat = ai_chat::load(user.id).await.unwrap_or_else(|error| {
                    tracing::warn!(error = %error, "failed to load chat for the sidebar");

                    None
                });

                (chat, true)
            }
            None => (None, false),
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            chat_error => request.session().ok().and_then(|session| session.get::<String>("chat_error")),
            chat,
            authenticated,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
