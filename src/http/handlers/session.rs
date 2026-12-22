use laravel::auth::Auth;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::User;

pub async fn show(auth: Auth<User>, session: Session) -> laravel::Result<Json<Value>> {
    let user = auth.user().await?;
    let authenticated = user.is_some();
    let csrf_token = laravel::session::csrf_token().ok();
    let status = session.pull::<String>("status");

    Ok(Json(json!({
        "user": user,
        "authenticated": authenticated,
        "csrfToken": csrf_token,
        "status": status,
    })))
}
