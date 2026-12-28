use laravel::prelude::*;

use crate::models::User;

pub async fn index() -> laravel::Result<Json<Vec<User>>> {
    let users = User::query().order_by(User::id).get().await?;

    Ok(Json(users))
}

pub async fn show(user: User) -> Json<User> {
    Json(user)
}
