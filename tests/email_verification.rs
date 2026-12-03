use app::http::handlers::auth::email_verification;
use app::http::handlers::dashboard;
use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn unverified_users_are_sent_to_the_notice(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(email_verification::show)?);

    app.get("/verify-email")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("auth/VerifyEmail")
        .equals("email", user.email.as_str());

    Ok(())
}

#[laravel::test]
async fn users_can_verify_their_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/verify-email").acting_as(&user).await.assert_redirect();

    let link = mail.queued::<VerificationEmail>()[0].mailable().url.clone();

    app.get(&link)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(dashboard::show)?);

    assert!(User::find_or_fail(user.id).await?.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn tampered_links_lead_back_to_the_notice(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get(format!("/verify-email/{}/not-a-hash", user.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(email_verification::show)?);

    assert!(User::find_or_fail(user.id).await?.email_verified_at.is_none());

    Ok(())
}
