use app::http::handlers::auth::{sessions, two_factor_challenges};
use app::http::handlers::dashboard;
use app::models::User;
use laravel::auth::social::{self, Provider};
use laravel::hash::PasswordHash;
use laravel::model::update;
use laravel::testing::prelude::*;

fn social_login_turned_off() -> Application {
    app::testing::configure()
        .with_env("SOCIAL_LOGIN_PROVIDERS", "")
        .create()
}

#[laravel::test]
async fn the_login_and_register_pages_list_the_offered_providers(app: Application) {
    for (uri, component) in [("/login", "auth/Login"), ("/register", "auth/Register")] {
        app.get(uri)
            .await
            .assert_inertia()
            .component(component)
            .equals("socialProviders", ["github", "google"]);
    }
}

#[laravel::test]
async fn new_users_can_sign_up_with_github(app: Application) -> laravel::Result<()> {
    let social = social::fake().with(
        Provider::GITHUB,
        social::User::fake("github-123")
            .name("Ada Lovelace")
            .verified_email("Ada@Example.com"),
    );

    app.get("/auth/github/redirect").await.assert_redirect();
    social.assert_redirected(Provider::GITHUB);

    app.get("/auth/github/callback")
        .await
        .assert_redirect_to(route!(dashboard::show)?);

    let user = User::first_where(User::email.eq("ada@example.com")).await?.unwrap();
    assert_eq!(user.name, "Ada Lovelace");
    assert_eq!(user.provider, Some(Provider::GITHUB));
    assert_eq!(user.provider_id.as_deref(), Some("github-123"));
    assert!(user.email_verified_at.is_some());
    assert!(!user.has_password());

    Ok(())
}

#[laravel::test]
async fn returning_users_are_found_by_their_provider_id(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    update!(user {
        provider: Provider::GITHUB,
        provider_id: "github-123"
    })
    .await?;

    let _social = social::fake().with(
        Provider::GITHUB,
        social::User::fake("github-123").verified_email("changed@example.com"),
    );

    app.get("/auth/github/callback")
        .await
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated_as(&user);

    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_verified_email_links_an_existing_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").verified_email(&user.email),
    );

    app.get("/auth/google/callback").await.assert_authenticated_as(&user);

    let user = User::find_or_fail(user.id).await?;
    assert_eq!(user.provider, Some(Provider::GOOGLE));
    assert!(user.has_password());

    Ok(())
}

#[laravel::test]
async fn linking_an_unverified_account_clears_its_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").verified_email(&user.email),
    );

    app.get("/auth/google/callback").await.assert_authenticated_as(&user);

    let user = User::find_or_fail(user.id).await?;
    assert!(!user.has_password());
    assert!(user.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn an_unverified_provider_email_is_refused(app: Application) -> laravel::Result<()> {
    let _social = social::fake().with(
        Provider::GITHUB,
        social::User::fake("github-123").unverified_email("someone@example.com"),
    );

    app.get("/auth/github/callback")
        .await
        .assert_redirect_to(route!(sessions::create)?)
        .assert_guest();

    app.assert_database_missing("users", json!({ "email": "someone@example.com" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn cancelling_at_the_provider_returns_to_the_login_page(app: Application) -> laravel::Result<()> {
    let _social = social::fake().denied(Provider::GOOGLE);

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to(route!(sessions::create)?)
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_with_two_factor_still_need_a_code(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().with_two_factor().create().await?;
    update!(user {
        provider: Provider::GITHUB,
        provider_id: "github-123"
    })
    .await?;

    let _social = social::fake().with(Provider::GITHUB, social::User::fake("github-123"));

    app.get("/auth/github/callback")
        .await
        .assert_redirect_to(route!(two_factor_challenges::create)?)
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn providers_that_are_not_offered_are_not_found(app: Application) {
    let _social = social::fake();

    app.get("/auth/microsoft/redirect").await.assert_not_found();
    app.get("/auth/microsoft/callback").await.assert_not_found();
}

#[laravel::test(app = social_login_turned_off)]
async fn turning_social_login_off_hides_every_provider(app: Application) {
    let _social = social::fake();

    app.get("/auth/github/redirect").await.assert_not_found();

    app.get("/login")
        .await
        .assert_inertia()
        .equals("socialProviders", Vec::<String>::new());
}

#[laravel::test]
async fn users_without_a_password_can_set_one(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    update!(user {
        password: None::<PasswordHash>
    })
    .await?;

    app.post("/settings/password")
        .acting_as(&user)
        .form([
            ("password", "new-secret-password"),
            ("password_confirmation", "new-secret-password"),
        ])
        .await
        .assert_redirect();

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-secret-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn users_with_a_password_must_change_it_instead(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/settings/password")
        .acting_as(&user)
        .form([
            ("password", "new-secret-password"),
            ("password_confirmation", "new-secret-password"),
        ])
        .await
        .assert_forbidden();

    Ok(())
}
