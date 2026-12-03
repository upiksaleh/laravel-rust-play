use laravel::db::seeder;

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    User::factory()
        .admin()
        .create()
        .name("Test User")
        .email("test@example.com")
        .await?;

    User::factory().count(24).create().await?;

    Ok(())
}
