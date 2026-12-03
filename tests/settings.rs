use app::http::handlers::auth::sessions;
use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_settings_pages_render(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for (uri, component) in [
        ("/settings/profile", "settings/Profile"),
        ("/settings/password", "settings/Password"),
        ("/settings/two-factor", "settings/TwoFactor"),
        ("/settings/api-tokens", "settings/ApiTokens"),
        ("/settings/sessions", "settings/Sessions"),
        ("/settings/activity", "settings/Activity"),
        ("/settings/appearance", "settings/Appearance"),
    ] {
        app.get(uri)
            .acting_as(&user)
            .await
            .assert_inertia()
            .component(component);
    }

    Ok(())
}

#[laravel::test]
async fn users_can_update_their_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", "New Name"), ("email", user.email.as_str())])
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;

    assert_eq!(user.name, "New Name");
    assert!(user.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn changing_the_email_requires_verifying_it_again(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", user.name.as_str()), ("email", "New@Example.com")])
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;

    assert_eq!(user.email, "new@example.com");
    assert!(user.email_verified_at.is_none());
    mail.assert_queued_where::<VerificationEmail>(|queued| queued.has_to("new@example.com"));

    Ok(())
}

#[laravel::test]
async fn the_email_must_not_belong_to_another_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.patch("/settings/profile")
        .acting_as(&user)
        .form([("name", user.name.as_str()), ("email", other.email.as_str())])
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn users_can_change_their_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "new-secret-password"),
            ("password_confirmation", "new-secret-password"),
        ])
        .await
        .assert_redirect()
        .assert_valid(&["current_password", "password"]);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-secret-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn changing_the_password_requires_the_current_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "wrong-password"),
            ("password", "new-secret-password"),
            ("password_confirmation", "new-secret-password"),
        ])
        .await
        .assert_invalid(&["current_password"]);

    Ok(())
}

#[laravel::test]
async fn users_can_log_out_their_other_sessions(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let credentials = [("email", user.email.as_str()), ("password", "password")];

    let other = app.post("/login").form(credentials).await;
    let current = app.post("/login").form(credentials).await;

    let logout = app
        .delete("/settings/sessions")
        .with_cookies_from(&current)
        .form([("password", "password")])
        .await;

    logout.assert_redirect();

    app.get("/dashboard")
        .with_cookies_from(&other)
        .await
        .assert_redirect_to(route!(sessions::create)?);

    app.get("/dashboard").with_cookies_from(&logout).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn users_can_delete_their_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect_to("/")
        .assert_guest();

    app.assert_model_missing(&user).await;

    Ok(())
}

#[laravel::test]
async fn deleting_an_account_requires_the_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.delete("/settings/profile")
        .acting_as(&user)
        .form([("password", "wrong-password")])
        .await
        .assert_invalid(&["password"]);

    app.assert_model_exists(&user).await;

    Ok(())
}
