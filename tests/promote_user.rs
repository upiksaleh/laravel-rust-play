use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_be_promoted_to_administrator(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.command(&format!("user:promote {}", user.email.to_uppercase()))
        .await
        .assert_successful();

    assert!(User::find_or_fail(user.id).await?.is_admin());

    Ok(())
}

#[laravel::test]
async fn promoting_an_unknown_email_fails(app: Application) {
    app.command("user:promote nobody@example.com")
        .await
        .assert_failed()
        .assert_error_output_contains("No user has the email address");
}
