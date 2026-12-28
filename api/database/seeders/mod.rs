use laravel::db::seeder;

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    User::factory().count(10).create().await?;

    // use laravel::model::create;
    // create!(User::factory() {
    //     name: "Test User",
    //     email: "test@example.com",
    // })
    // .await?;

    Ok(())
}
