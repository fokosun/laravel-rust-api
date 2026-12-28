use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_are_listed_by_id(app: Application) -> laravel::Result<()> {
    let first = User::factory().create().await?;
    let second = User::factory().unverified().create().await?;

    app.get("/api/users")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "application/json")
        .assert_exact_json(json!([public_fields(&first), public_fields(&second)]));

    Ok(())
}

#[laravel::test]
async fn an_empty_user_list_is_a_json_array(app: Application) {
    app.get("/api/users").await.assert_ok().assert_exact_json(json!([]));
}

#[laravel::test]
async fn a_user_is_returned_by_id(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(format!("/api/users/{}", user.id))
        .await
        .assert_ok()
        .assert_header_contains("content-type", "application/json")
        .assert_exact_json(public_fields(&user));

    Ok(())
}

#[laravel::test]
async fn a_missing_user_returns_not_found(app: Application) {
    app.get("/api/users/0")
        .await
        .assert_not_found()
        .assert_header_contains("content-type", "application/json");
}

fn public_fields(user: &User) -> serde_json::Value {
    json!({
        "id": user.id,
        "name": user.name,
        "email": user.email,
        "email_verified_at": user.email_verified_at,
        "created_at": user.created_at,
        "updated_at": user.updated_at,
    })
}
