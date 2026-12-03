use app::http::handlers::auth::sessions;
use app::models::{Activity, ActivityEvent, BrowserSession, User};
use laravel::testing::prelude::*;

fn database_sessions() -> Application {
    app::testing::configure()
        .with_env("SESSION_DRIVER", "database")
        .create()
}

async fn stored_session(user: &User) -> laravel::Result<BrowserSession> {
    Ok(BrowserSession::first_where(BrowserSession::user_id.eq(user.id))
        .await?
        .expect("the login should store a session"))
}

#[laravel::test(app = database_sessions)]
async fn users_see_their_signed_in_devices(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let credentials = [("email", user.email.as_str()), ("password", "password")];

    app.post("/login").form(credentials).await;
    let other = stored_session(&user).await?;
    let current = app.post("/login").form(credentials).await;
    app.post("/login")
        .form([("email", stranger.email.as_str()), ("password", "password")])
        .await;

    app.get("/settings/sessions")
        .with_cookies_from(&current)
        .await
        .assert_inertia()
        .component("settings/Sessions")
        .has_count("sessions", 2)
        .satisfies("currentSession", |handle: String| {
            handle != BrowserSession::handle(&other.id)
        })
        .satisfies("sessions", |sessions: Vec<serde_json::Value>| {
            sessions
                .iter()
                .any(|session| session["id"] == BrowserSession::handle(&other.id))
                && sessions.iter().all(|session| session["id"] != other.id.as_str())
        });

    Ok(())
}

#[laravel::test(app = database_sessions)]
async fn users_can_log_out_another_device(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let credentials = [("email", user.email.as_str()), ("password", "password")];

    let other = app
        .post("/login")
        .form([credentials[0], credentials[1], ("remember", "1")])
        .await;
    let other_session = stored_session(&user).await?;
    let current = app.post("/login").form(credentials).await;

    app.delete(format!(
        "/settings/sessions/{}",
        BrowserSession::handle(&other_session.id)
    ))
    .with_cookies_from(&current)
    .await
    .assert_redirect();

    app.assert_database_missing("sessions", json!({ "id": other_session.id }))
        .await;

    app.get("/dashboard")
        .with_cookies_from(&other)
        .await
        .assert_redirect_to(route!(sessions::create)?);

    app.get("/dashboard").with_cookies_from(&current).await.assert_ok();

    let activity = Activity::first_where(Activity::event.eq(ActivityEvent::SessionRevoked)).await?;
    assert_eq!(activity.map(|activity| activity.user_id), Some(user.id));

    Ok(())
}

#[laravel::test(app = database_sessions)]
async fn users_cannot_log_out_someone_elses_device(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let stranger = User::factory().create().await?;

    app.post("/login")
        .form([("email", stranger.email.as_str()), ("password", "password")])
        .await;
    let stranger_session = stored_session(&stranger).await?;
    let current = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    app.delete(format!(
        "/settings/sessions/{}",
        BrowserSession::handle(&stranger_session.id)
    ))
    .with_cookies_from(&current)
    .await
    .assert_not_found();

    app.assert_database_has("sessions", json!({ "id": stranger_session.id }))
        .await;

    Ok(())
}
