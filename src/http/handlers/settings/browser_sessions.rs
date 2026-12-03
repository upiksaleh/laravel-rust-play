use laravel::auth::RememberToken;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Activity, ActivityEvent, BrowserSession, User};

pub async fn index(Authenticated(user): Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let sessions = BrowserSession::active_for(&user).await?;

    Ok(inertia::render(
        "settings/Sessions",
        props! { sessions, currentSession => BrowserSession::handle(&session.id()) },
    ))
}

pub async fn destroy(
    Authenticated(mut user): Authenticated<User>,
    session: Session,
    Params(handle): Params<String>,
) -> laravel::Result<Redirect> {
    let revoked = BrowserSession::active_for(&user)
        .await?
        .into_iter()
        .find(|browser| BrowserSession::handle(&browser.id) == handle && browser.id != session.id())
        .or_abort(404)?;

    revoked.delete().await?;

    // The revoked device may hold a remember cookie that would sign it straight back in...
    update!(user {
        remember_token: None::<RememberToken>
    })
    .await?;

    Activity::record(&user, ActivityEvent::SessionRevoked).await?;

    inertia::flash("toast", "Session logged out.")?;

    Ok(redirect!(index))
}
