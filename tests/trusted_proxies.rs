use std::net::IpAddr;

use app::models::{Activity, User};
use laravel::testing::prelude::*;

fn behind_a_proxy() -> Application {
    app::testing::configure()
        .with_env("TRUSTED_PROXIES", "10.0.0.0/8")
        .create()
}

async fn logged_in_from(app: &Application, proxy: [u8; 4]) -> laravel::Result<Option<IpAddr>> {
    let user = User::factory().create().await?;

    app.post("/login")
        .with_ip(proxy)
        .header("X-Forwarded-For", "203.0.113.7")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_authenticated_as(&user);

    let activity = Activity::first_where(Activity::user_id.eq(user.id))
        .await?
        .expect("the login should be recorded");

    Ok(activity.ip_address)
}

#[laravel::test(app = behind_a_proxy)]
async fn client_addresses_come_from_trusted_proxies(app: Application) -> laravel::Result<()> {
    let address = logged_in_from(&app, [10, 0, 0, 2]).await?;

    assert_eq!(address, Some(IpAddr::from([203, 0, 113, 7])));

    Ok(())
}

#[laravel::test]
async fn no_proxy_is_trusted_by_default(app: Application) -> laravel::Result<()> {
    let address = logged_in_from(&app, [10, 0, 0, 2]).await?;

    assert_eq!(address, Some(IpAddr::from([10, 0, 0, 2])));

    Ok(())
}
