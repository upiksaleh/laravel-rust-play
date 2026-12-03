use app::http::handlers::admin::users;
use app::http::handlers::dashboard;
use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admins_can_impersonate_members_and_return(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let member = User::factory().create().await?;

    let impersonating = app
        .post(format!("/admin/users/{}/impersonation", member.id))
        .acting_as(&admin)
        .await;

    impersonating
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated_as(&member)
        .assert_session_has("impersonator_id", admin.id);

    app.get("/dashboard")
        .with_cookies_from(&impersonating)
        .await
        .assert_inertia()
        .equals("auth.user.id", member.id)
        .equals("auth.impersonating", true);

    app.delete("/impersonation")
        .with_cookies_from(&impersonating)
        .await
        .assert_redirect_to(route!(users::edit, &member)?)
        .assert_authenticated_as(&admin)
        .assert_session_missing("impersonator_id");

    for event in ["impersonation_started", "impersonation_ended"] {
        app.assert_database_has(
            "activities",
            json!({ "user_id": member.id, "causer_id": admin.id, "event": event }),
        )
        .await;
    }

    Ok(())
}

#[laravel::test]
async fn actions_while_impersonating_are_attributed_to_the_admin(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let member = User::factory().create().await?;

    let impersonating = app
        .post(format!("/admin/users/{}/impersonation", member.id))
        .acting_as(&admin)
        .await;

    app.post("/settings/api-tokens")
        .with_cookies_from(&impersonating)
        .form([("name", "Deploy script"), ("expiration", "never")])
        .await
        .assert_redirect();

    app.assert_database_has(
        "activities",
        json!({ "user_id": member.id, "causer_id": admin.id, "event": "api_token_created" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn logging_out_while_impersonating_leaves_the_member_signed_in_elsewhere(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let member = User::factory().create().await?;

    let impersonating = app
        .post(format!("/admin/users/{}/impersonation", member.id))
        .acting_as(&admin)
        .await;

    app.post("/logout")
        .with_cookies_from(&impersonating)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    assert!(User::find_or_fail(member.id).await?.remember_token.is_none());

    Ok(())
}

#[laravel::test]
async fn only_members_in_good_standing_can_be_impersonated(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let other_admin = User::factory().admin().create().await?;
    let suspended = User::factory().suspended().create().await?;
    let member = User::factory().create().await?;

    for target in [&admin, &other_admin, &suspended] {
        app.post(format!("/admin/users/{}/impersonation", target.id))
            .acting_as(&admin)
            .await
            .assert_forbidden()
            .assert_session_missing("impersonator_id");
    }

    app.post(format!("/admin/users/{}/impersonation", admin.id))
        .acting_as(&member)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn stopping_without_impersonating_is_not_found(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;

    app.delete("/impersonation").acting_as(&member).await.assert_not_found();

    Ok(())
}
