use app::http::handlers::auth::sessions;
use app::models::{ApiToken, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_can_suspend_and_unsuspend_users(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;

    app.post(format!("/admin/users/{}/suspension", user.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    assert!(User::find_or_fail(user.id).await?.is_suspended());
    app.assert_database_has(
        "activities",
        json!({ "user_id": user.id, "causer_id": admin.id, "event": "suspended" }),
    )
    .await;

    app.delete(format!("/admin/users/{}/suspension", user.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    assert!(!User::find_or_fail(user.id).await?.is_suspended());
    app.assert_database_has(
        "activities",
        json!({ "user_id": user.id, "causer_id": admin.id, "event": "unsuspended" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn only_admins_suspend_other_accounts(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let member = User::factory().create().await?;
    let user = User::factory().create().await?;

    app.post(format!("/admin/users/{}/suspension", user.id))
        .acting_as(&member)
        .await
        .assert_forbidden();

    app.post(format!("/admin/users/{}/suspension", admin.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    assert!(!User::find_or_fail(user.id).await?.is_suspended());
    assert!(!User::find_or_fail(admin.id).await?.is_suspended());

    Ok(())
}

#[laravel::test]
async fn suspended_users_cannot_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().suspended().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to(route!(sessions::create)?)
        .assert_session_has("status", "This account has been suspended.")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn suspended_users_are_logged_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().suspended().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(sessions::create)?)
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn suspended_users_api_tokens_stop_working(app: Application) -> laravel::Result<()> {
    let user = User::factory().suspended().create().await?;
    let (_, plain_text) = ApiToken::issue(&user, "Deploy script", None).await?;

    app.get("/api/user").token(&plain_text).await.assert_unauthorized();

    Ok(())
}
