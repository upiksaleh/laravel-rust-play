use app::models::{Activity, ActivityEvent, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn logging_in_is_recorded_with_where_it_came_from(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .header("User-Agent", "Mozilla/5.0 (Macintosh) Firefox/140.0")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_authenticated_as(&user);

    let activity = Activity::first_where(Activity::user_id.eq(user.id))
        .await?
        .expect("the login should be recorded");

    assert_eq!(activity.event, ActivityEvent::LoggedIn);
    assert!(activity.ip_address.is_some());
    assert_eq!(
        activity.user_agent.as_deref(),
        Some("Mozilla/5.0 (Macintosh) Firefox/140.0")
    );
    assert_eq!(activity.causer_id, None);

    Ok(())
}

#[laravel::test]
async fn failed_logins_are_recorded_for_existing_accounts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_guest();

    app.post("/login")
        .form([("email", "nobody@example.com"), ("password", "wrong-password")])
        .await
        .assert_guest();

    app.assert_database_count("activities", 1).await;
    app.assert_database_has("activities", json!({ "user_id": user.id, "event": "login_failed" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn security_changes_are_recorded(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "new-secret-password"),
            ("password_confirmation", "new-secret-password"),
        ])
        .await
        .assert_redirect();

    app.post("/settings/api-tokens")
        .acting_as(&user)
        .form([("name", "Deploy script"), ("expiration", "never")])
        .await
        .assert_redirect();

    for event in ["password_changed", "api_token_created"] {
        app.assert_database_has("activities", json!({ "user_id": user.id, "event": event }))
            .await;
    }

    Ok(())
}

#[laravel::test]
async fn users_see_only_their_own_activity(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    Activity::record(&user, ActivityEvent::LoggedIn).await?;
    Activity::record(&other, ActivityEvent::LoggedIn).await?;
    Activity::record_by(&admin, &user, ActivityEvent::PasswordChanged).await?;

    app.get("/settings/activity")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("settings/Activity")
        .has_count("activities.data", 1)
        .equals("activities.data.0.event", "logged_in");

    Ok(())
}

#[laravel::test]
async fn admins_see_everyones_activity(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    Activity::record(&user, ActivityEvent::LoggedIn).await?;
    Activity::record(&other, ActivityEvent::LoggedIn).await?;
    Activity::record_by(&admin, &user, ActivityEvent::Suspended).await?;

    app.get("/admin/activity")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("admin/Activity")
        .has_count("activities.data", 3)
        .equals("activities.data.0.causer.name", admin.name.as_str());

    app.get(format!("/admin/activity?user={}", user.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("activities.data", 2)
        .equals("subject.id", user.id);

    app.get("/admin/activity").acting_as(&user).await.assert_forbidden();

    Ok(())
}
