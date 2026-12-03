use app::http::handlers::admin::users;
use app::models::{Role, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn members_cannot_open_the_admin_area(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;

    for uri in ["/admin", "/admin/users", "/admin/users/create"] {
        app.get(uri).acting_as(&member).await.assert_forbidden();
    }

    app.get(format!("/admin/users/{}/edit", member.id))
        .acting_as(&member)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn admins_see_user_statistics(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    User::factory().unverified().create().await?;

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("admin/Dashboard")
        .equals("stats.total", 2)
        .equals("stats.new_this_week", 2)
        .equals("stats.unverified", 1)
        .equals("stats.admins", 1)
        .has_count("recentUsers", 2)
        .equals("auth.can.manageUsers", true);

    Ok(())
}

#[laravel::test]
async fn admins_can_search_and_filter_users(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    create!(User::factory() { name: "Ada Lovelace" }).await?;
    create!(User::factory() { name: "Grace Hopper" }).await?;

    app.get("/admin/users?search=lovelace")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("admin/users/Index")
        .has_count("users.data", 1)
        .equals("users.data.0.name", "Ada Lovelace")
        .equals("filters.search", "lovelace");

    app.get("/admin/users?role=admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("users.data", 1)
        .equals("users.data.0.id", admin.id);

    app.get("/admin/users?sort=name&direction=asc&role=bogus")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("users.data", 3)
        .equals("users.data.0.name", "Ada Lovelace")
        .equals("filters.role", json!(null));

    Ok(())
}

#[laravel::test]
async fn admins_can_open_the_user_forms(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;

    app.get("/admin/users/create")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("admin/users/Create");

    app.get(format!("/admin/users/{}/edit", user.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("admin/users/Edit")
        .equals("user.email", user.email.as_str())
        .equals("canDelete", true)
        .missing("user.password");

    app.get(format!("/admin/users/{}/edit", admin.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("canDelete", false);

    Ok(())
}

#[laravel::test]
async fn admins_can_create_users(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/admin/users")
        .acting_as(&admin)
        .form([
            ("name", "Grace Hopper"),
            ("email", "Grace@Example.com"),
            ("role", "admin"),
            ("password", "secret-password"),
            ("password_confirmation", "secret-password"),
        ])
        .await
        .assert_redirect_to(route!(users::index)?);

    app.assert_database_has("users", json!({ "email": "grace@example.com", "role": "admin" }))
        .await;

    app.post("/login")
        .form([("email", "grace@example.com"), ("password", "secret-password")])
        .await
        .assert_authenticated();

    Ok(())
}

#[laravel::test]
async fn creating_a_user_validates_the_input(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/admin/users")
        .acting_as(&admin)
        .form([
            ("name", ""),
            ("email", admin.email.as_str()),
            ("role", "owner"),
            ("password", "short"),
        ])
        .await
        .assert_invalid(&["name", "email", "role", "password"]);

    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn members_cannot_create_users(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;

    app.post("/admin/users")
        .acting_as(&member)
        .form([
            ("name", "Grace Hopper"),
            ("email", "grace@example.com"),
            ("role", "admin"),
            ("password", "secret-password"),
            ("password_confirmation", "secret-password"),
        ])
        .await
        .assert_forbidden();

    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn members_cannot_change_or_delete_users(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.put(format!("/admin/users/{}", member.id))
        .acting_as(&member)
        .form([
            ("name", member.name.as_str()),
            ("email", member.email.as_str()),
            ("role", "admin"),
        ])
        .await
        .assert_forbidden();

    app.delete(format!("/admin/users/{}", other.id))
        .acting_as(&member)
        .await
        .assert_forbidden();

    assert!(!User::find_or_fail(member.id).await?.is_admin());
    app.assert_model_exists(&other).await;

    Ok(())
}

#[laravel::test]
async fn admins_can_update_users_without_changing_the_password(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;

    app.put(format!("/admin/users/{}", user.id))
        .acting_as(&admin)
        .form([
            ("name", "Renamed"),
            ("email", user.email.as_str()),
            ("role", "admin"),
            ("password", ""),
            ("password_confirmation", ""),
        ])
        .await
        .assert_redirect_to(route!(users::index)?);

    let updated = User::find_or_fail(user.id).await?;

    assert_eq!(updated.name, "Renamed");
    assert_eq!(updated.role, Role::Admin);
    assert!(updated.email_verified_at.is_some());

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn admins_can_set_a_new_password(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;

    app.put(format!("/admin/users/{}", user.id))
        .acting_as(&admin)
        .form([
            ("name", user.name.as_str()),
            ("email", user.email.as_str()),
            ("role", "member"),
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
async fn admins_cannot_remove_their_own_admin_role(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put(format!("/admin/users/{}", admin.id))
        .acting_as(&admin)
        .form([
            ("name", admin.name.as_str()),
            ("email", admin.email.as_str()),
            ("role", "member"),
        ])
        .await
        .assert_invalid(&["role"]);

    assert!(User::find_or_fail(admin.id).await?.is_admin());

    Ok(())
}

#[laravel::test]
async fn admins_can_delete_other_users(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;

    app.delete(format!("/admin/users/{}", user.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to(route!(users::index)?);

    app.assert_model_missing(&user).await;

    Ok(())
}

#[laravel::test]
async fn admins_cannot_delete_themselves(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.delete(format!("/admin/users/{}", admin.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    app.assert_model_exists(&admin).await;

    Ok(())
}
