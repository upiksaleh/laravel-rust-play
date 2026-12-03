use app::http::handlers::auth::sessions;
use app::http::handlers::settings::api_tokens;
use app::models::{ApiToken, User};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

#[laravel::test]
async fn guests_cannot_manage_api_tokens(app: Application) -> laravel::Result<()> {
    app.get("/settings/api-tokens")
        .await
        .assert_redirect_to(route!(sessions::create)?);

    Ok(())
}

#[laravel::test]
async fn users_see_only_their_own_tokens(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let someone_else = User::factory().create().await?;
    ApiToken::issue(&user, "Deploy script", None).await?;
    ApiToken::issue(&someone_else, "Not mine", None).await?;

    app.get("/settings/api-tokens")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("settings/ApiTokens")
        .has_count("tokens", 1)
        .equals("tokens.0.name", "Deploy script")
        .missing("tokens.0.token");

    Ok(())
}

#[laravel::test]
async fn users_can_create_a_token(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.freeze_second();

    let response = app
        .post("/settings/api-tokens")
        .acting_as(&user)
        .form([("name", "Deploy script"), ("expiration", "thirty_days")])
        .await;

    response.assert_redirect_to(route!(api_tokens::index)?);

    let token = ApiToken::first_where(ApiToken::user_id.eq(user.id))
        .await?
        .expect("the token should be stored");

    assert_eq!(token.name, "Deploy script");
    assert_eq!(token.token.len(), 64, "only the SHA-256 hash should be stored");
    assert_eq!(token.expires_at, Some(laravel::now().timestamp().plus(30.days())));

    app.get("/settings/api-tokens")
        .acting_as(&user)
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .has_flash("apiToken");

    Ok(())
}

#[laravel::test]
async fn tokens_can_be_created_without_an_expiration(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/settings/api-tokens")
        .acting_as(&user)
        .form([("name", "CI"), ("expiration", "never")])
        .await
        .assert_redirect();

    let token = ApiToken::first_where(ApiToken::user_id.eq(user.id))
        .await?
        .expect("the token should be stored");

    assert_eq!(token.expires_at, None::<Timestamp>);

    Ok(())
}

#[laravel::test]
async fn a_token_needs_a_name_and_a_known_expiration(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/settings/api-tokens")
        .acting_as(&user)
        .form([("name", ""), ("expiration", "forever")])
        .await
        .assert_invalid(&["name", "expiration"]);

    app.assert_database_missing("api_tokens", json!({ "user_id": user.id }))
        .await;

    Ok(())
}

#[laravel::test]
async fn users_can_delete_their_tokens(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (token, _) = ApiToken::issue(&user, "Deploy script", None).await?;

    app.delete(format!("/settings/api-tokens/{}", token.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(api_tokens::index)?);

    app.assert_model_missing(&token).await;

    Ok(())
}

#[laravel::test]
async fn users_cannot_delete_someone_elses_token(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let someone_else = User::factory().create().await?;
    let (token, _) = ApiToken::issue(&someone_else, "Not mine", None).await?;

    app.delete(format!("/settings/api-tokens/{}", token.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    app.assert_model_exists(&token).await;

    Ok(())
}

#[laravel::test]
async fn a_token_authenticates_api_requests(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (token, plain_text) = ApiToken::issue(&user, "Deploy script", None).await?;

    app.get("/api/user")
        .token(&plain_text)
        .await
        .assert_ok()
        .assert_json_path("id", user.id)
        .assert_json_path("email", user.email.as_str())
        .assert_json_missing_path("password");

    let token = ApiToken::find_or_fail(token.id).await?;
    assert!(token.last_used_at.is_some());

    Ok(())
}

#[laravel::test]
async fn api_requests_without_a_valid_token_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (token, plain_text) = ApiToken::issue(&user, "Deploy script", None).await?;

    app.get("/api/user")
        .header("accept", "application/json")
        .await
        .assert_unauthorized();

    app.get("/api/user")
        .header("accept", "application/json")
        .token("not-a-real-token")
        .await
        .assert_unauthorized();

    token.delete().await?;

    app.get("/api/user")
        .header("accept", "application/json")
        .token(&plain_text)
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn expired_tokens_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let expires_at = laravel::now().timestamp().plus(7.days());
    let (_, plain_text) = ApiToken::issue(&user, "Deploy script", Some(expires_at)).await?;

    app.travel(8.days());

    app.get("/api/user")
        .header("accept", "application/json")
        .token(&plain_text)
        .await
        .assert_unauthorized();

    Ok(())
}
