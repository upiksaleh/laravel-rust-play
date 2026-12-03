use laravel::event::{Event, listener};
use laravel::model::{Deleted, Updated};
use laravel::storage;

use crate::events::ExampleEvent;
use crate::models::User;

#[listener]
pub async fn handle_example(event: Event<ExampleEvent>) {
    tracing::info!(id = event.id, "Example event received");
}

#[listener]
pub async fn delete_replaced_avatar(event: Event<Updated<User>>) -> laravel::Result<()> {
    if !event.changes.has(User::avatar_path) {
        return Ok(());
    }

    delete_avatar(event.changes.old(User::avatar_path)).await
}

#[listener]
pub async fn delete_avatar_of_deleted_user(event: Event<Deleted<User>>) -> laravel::Result<()> {
    delete_avatar(&event.model.avatar_path).await
}

async fn delete_avatar(path: &Option<String>) -> laravel::Result<()> {
    if let Some(path) = path {
        storage::disk("public")?.delete(path).await?;
    }

    Ok(())
}
