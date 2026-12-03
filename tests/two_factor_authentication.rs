use app::http::handlers::auth::{sessions, two_factor_challenges};
use app::http::handlers::dashboard;
use app::models::User;
use app::support::two_factor;
use laravel::model::update;
use laravel::testing::prelude::*;
use totp_rs::{Builder, Secret};

fn two_factor_turned_off() -> Application {
    app::testing::configure()
        .with_env("TWO_FACTOR_ENABLED", "false")
        .create()
}

fn current_code(user: &User) -> String {
    let secret = user
        .two_factor_secret
        .as_deref()
        .expect("the user should have a two-factor secret");
    let now = laravel::now().timestamp().as_second().try_into().unwrap();

    Builder::new()
        .with_secret(Secret::try_from_base32(secret).unwrap())
        .build()
        .unwrap()
        .generate(now)
        .to_string()
}

fn pending_login(user: &User) -> serde_json::Value {
    json!({ "login": { "id": user.id, "remember": false } })
}

#[laravel::test]
async fn users_with_two_factor_are_asked_for_a_code_after_their_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_two_factor().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to(route!(two_factor_challenges::create)?)
        .assert_session_has("login.id", user.id)
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_without_two_factor_log_in_directly(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn the_challenge_page_needs_a_pending_login(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_two_factor().create().await?;

    app.get("/two-factor-challenge")
        .await
        .assert_redirect_to(route!(sessions::create)?);

    app.get("/two-factor-challenge")
        .with_session(pending_login(&user))
        .await
        .assert_inertia()
        .component("auth/TwoFactorChallenge");

    Ok(())
}

#[laravel::test]
async fn a_valid_code_completes_the_login(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_two_factor().create().await?;

    app.post("/two-factor-challenge")
        .with_session(pending_login(&user))
        .form([("code", current_code(&user).as_str())])
        .await
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_session_missing("login.id")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn an_invalid_code_is_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_two_factor().create().await?;

    app.post("/two-factor-challenge")
        .with_session(pending_login(&user))
        .form([("code", "000000")])
        .await
        .assert_invalid(&["code"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_code_cannot_be_used_twice(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_two_factor().create().await?;
    let code = current_code(&user);

    app.post("/two-factor-challenge")
        .with_session(pending_login(&user))
        .form([("code", code.as_str())])
        .await
        .assert_authenticated_as(&user);

    app.post("/two-factor-challenge")
        .with_session(pending_login(&user))
        .form([("code", code.as_str())])
        .await
        .assert_invalid(&["code"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_recovery_code_works_only_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_two_factor().create().await?;
    let recovery_code = user.two_factor_recovery_codes.as_ref().unwrap()[0].clone();

    app.post("/two-factor-challenge")
        .with_session(pending_login(&user))
        .form([("recovery_code", recovery_code.as_str())])
        .await
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated_as(&user);

    let user = User::find_or_fail(user.id).await?;
    let remaining = user.two_factor_recovery_codes.as_ref().unwrap();
    assert_eq!(remaining.len(), 7);
    assert!(!remaining.contains(&recovery_code));

    app.post("/two-factor-challenge")
        .with_session(pending_login(&user))
        .form([("recovery_code", recovery_code.as_str())])
        .await
        .assert_invalid(&["recovery_code"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_start_setting_up_two_factor(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/settings/two-factor")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;
    assert!(user.two_factor_secret.is_some());
    assert!(!user.has_two_factor());

    app.get("/settings/two-factor")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("settings/TwoFactor")
        .equals("enabled", false)
        .has("setup.qrCodeSvg")
        .equals("setup.secret", user.two_factor_secret.as_deref());

    Ok(())
}

#[laravel::test]
async fn setting_up_two_factor_requires_the_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/settings/two-factor")
        .acting_as(&user)
        .form([("password", "wrong-password")])
        .await
        .assert_invalid(&["password"]);

    assert!(User::find_or_fail(user.id).await?.two_factor_secret.is_none());

    Ok(())
}

#[laravel::test]
async fn a_valid_code_confirms_two_factor_and_shows_recovery_codes(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    update!(user {
        two_factor_secret: two_factor::generate_secret()
    })
    .await?;

    let confirmation = app
        .post("/settings/two-factor/confirmation")
        .acting_as(&user)
        .form([("code", current_code(&user).as_str())])
        .await;

    confirmation.assert_redirect();

    let user = User::find_or_fail(user.id).await?;
    assert!(user.has_two_factor());
    assert_eq!(user.two_factor_recovery_codes.as_ref().unwrap().len(), 8);

    app.get("/settings/two-factor")
        .acting_as(&user)
        .with_cookies_from(&confirmation)
        .await
        .assert_inertia()
        .equals("enabled", true)
        .equals("setup", json!(null))
        .flash("recoveryCodes", user.two_factor_recovery_codes.as_deref());

    Ok(())
}

#[laravel::test]
async fn a_wrong_code_does_not_confirm_two_factor(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    update!(user {
        two_factor_secret: two_factor::generate_secret()
    })
    .await?;

    app.post("/settings/two-factor/confirmation")
        .acting_as(&user)
        .form([("code", "000000")])
        .await
        .assert_invalid(&["code"]);

    assert!(!User::find_or_fail(user.id).await?.has_two_factor());

    Ok(())
}

#[laravel::test]
async fn users_can_regenerate_their_recovery_codes(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_two_factor().create().await?;

    app.post("/settings/two-factor/recovery-codes")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect();

    let regenerated = User::find_or_fail(user.id).await?;
    assert_ne!(
        regenerated.two_factor_recovery_codes.as_deref(),
        user.two_factor_recovery_codes.as_deref(),
    );

    Ok(())
}

#[laravel::test]
async fn users_can_turn_off_two_factor(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_two_factor().create().await?;

    app.delete("/settings/two-factor")
        .acting_as(&user)
        .form([("password", "password")])
        .await
        .assert_redirect();

    let user = User::find_or_fail(user.id).await?;
    assert!(!user.has_two_factor());
    assert!(user.two_factor_secret.is_none());
    assert!(user.two_factor_recovery_codes.is_none());

    Ok(())
}

#[laravel::test(app = two_factor_turned_off)]
async fn turning_two_factor_off_skips_the_challenge_and_hides_the_settings(app: Application) -> laravel::Result<()> {
    let user = User::factory().with_two_factor().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated_as(&user);

    app.get("/settings/two-factor")
        .acting_as(&user)
        .await
        .assert_not_found();
    app.get("/two-factor-challenge").await.assert_not_found();

    Ok(())
}
