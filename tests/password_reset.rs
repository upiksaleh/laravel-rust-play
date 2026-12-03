use app::http::handlers::auth::sessions;
use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_reset_their_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let token = mail.queued::<ResetPasswordEmail>()[0].mailable().token.clone();

    app.get(format!("/reset-password/{token}?email={}", user.email))
        .await
        .assert_inertia()
        .component("auth/ResetPassword")
        .equals("token", token.as_str())
        .equals("email", user.email.as_str());

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "new-secret-password"),
            ("password_confirmation", "new-secret-password"),
        ])
        .await
        .assert_redirect_to(route!(sessions::create)?);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-secret-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn unknown_emails_get_the_same_response(app: Application) {
    let mail = mail::fake();

    app.post("/forgot-password")
        .form([("email", "nobody@example.com")])
        .await
        .assert_redirect()
        .assert_session_has("status", "If that email has an account, we've sent it a reset link.");

    mail.assert_nothing_sent();
}

#[laravel::test]
async fn invalid_reset_tokens_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/reset-password")
        .from("/reset-password/not-a-token")
        .form([
            ("token", "not-a-token"),
            ("email", user.email.as_str()),
            ("password", "new-secret-password"),
            ("password_confirmation", "new-secret-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}
