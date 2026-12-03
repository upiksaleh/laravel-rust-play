use app::http::handlers::dashboard;
use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_registration_page_renders(app: Application) {
    app.get("/register").await.assert_inertia().component("auth/Register");
}

#[laravel::test]
async fn new_users_can_register(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.post("/register")
        .form([
            ("name", "Ada Lovelace"),
            ("email", "Ada@Example.com"),
            ("password", "secret-password"),
            ("password_confirmation", "secret-password"),
        ])
        .await
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated();

    app.assert_database_has(
        "users",
        json!({ "email": "ada@example.com", "role": "member", "email_verified_at": null }),
    )
    .await;

    mail.assert_queued_where::<VerificationEmail>(|queued| queued.has_to("ada@example.com"));

    Ok(())
}

#[laravel::test]
async fn registration_requires_an_unused_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/register")
        .from("/register")
        .form([
            ("name", "Someone Else"),
            ("email", user.email.as_str()),
            ("password", "secret-password"),
            ("password_confirmation", "secret-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn registration_requires_a_confirmed_password(app: Application) {
    app.post("/register")
        .from("/register")
        .form([
            ("name", "Ada Lovelace"),
            ("email", "ada@example.com"),
            ("password", "secret-password"),
            ("password_confirmation", "something-else"),
        ])
        .await
        .assert_redirect_back_with_errors(&["password"]);

    app.assert_database_count("users", 0).await;
}
