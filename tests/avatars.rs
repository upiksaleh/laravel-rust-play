use app::models::User;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_upload_an_avatar(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    app.put("/settings/avatar")
        .acting_as(&user)
        .attach("avatar", Attachment::fake_image("me.png", 200, 200))
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;
    let path = user.avatar_path.as_deref().expect("the avatar path is saved");

    let url = format!("/storage/{path}");

    disk.assert_exists(path).await;

    app.get("/settings/profile")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("auth.user.avatar_url", &url);

    app.get(&url).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn uploading_a_new_avatar_deletes_the_old_one(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let mut user = User::factory().create().await?;

    disk.put("avatars/old.png", "old").await?;
    user.update().avatar_path("avatars/old.png").await?;

    app.put("/settings/avatar")
        .acting_as(&user)
        .attach("avatar", Attachment::fake_image("me.png", 200, 200))
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;

    assert_ne!(user.avatar_path.as_deref(), Some("avatars/old.png"));
    disk.assert_missing("avatars/old.png").await;

    Ok(())
}

#[laravel::test]
async fn the_avatar_must_be_an_image(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let user = User::factory().create().await?;

    app.put("/settings/avatar")
        .acting_as(&user)
        .attach("avatar", Attachment::from_data("not an image", "me.png"))
        .await
        .assert_invalid(&["avatar"]);

    assert!(User::find_or_fail(user.id).await?.avatar_path.is_none());

    Ok(())
}

#[laravel::test]
async fn users_can_remove_their_avatar(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let mut user = User::factory().create().await?;

    disk.put("avatars/me.png", "avatar").await?;
    user.update().avatar_path("avatars/me.png").await?;

    app.delete("/settings/avatar").acting_as(&user).await.assert_redirect();

    assert!(User::find_or_fail(user.id).await?.avatar_path.is_none());
    disk.assert_missing("avatars/me.png").await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_user_deletes_their_avatar(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let mut user = User::factory().create().await?;

    disk.put("avatars/me.png", "avatar").await?;
    user.update().avatar_path("avatars/me.png").await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect();

    disk.assert_missing("avatars/me.png").await;

    Ok(())
}
