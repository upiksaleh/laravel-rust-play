use laravel::auth::Auth;
use laravel::prelude::*;

use crate::http::handlers::admin::users;
use crate::http::handlers::dashboard;
use crate::models::{User, UserPolicy};
use crate::support::impersonation;

pub async fn store(
    admin: Authenticated<User>,
    auth: Auth<User>,
    session: Session,
    user: User,
) -> laravel::Result<Redirect> {
    admin.authorize(UserPolicy::impersonate, &user).await?;

    impersonation::start(&auth, &session, &admin, &user).await?;

    Ok(redirect!(dashboard::show))
}

pub async fn destroy(auth: Auth<User>, session: Session) -> laravel::Result<Redirect> {
    let user = impersonation::stop(&auth, &session).await?.or_abort(404)?;

    Ok(redirect!(users::edit, &user))
}
