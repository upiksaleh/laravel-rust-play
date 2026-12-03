use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::http::handlers::auth::account_suspended;
use crate::models::{ActivityOrigin, User};
use crate::support::impersonation;

#[middleware]
pub async fn add_activity_origin(request: Request, next: Next) -> Response {
    ActivityOrigin {
        ip_address: Some(request.ip()),
        user_agent: request.header("user-agent").map(str::to_owned),
        impersonator_id: request.session().ok().and_then(impersonation::impersonator_id),
    }
    .remember();

    next.run(request).await
}

#[middleware]
pub async fn log_out_suspended_users(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if auth.user().await?.is_some_and(|user| user.is_suspended()) {
        auth.logout().await?;

        return Ok(account_suspended().into_response());
    }

    Ok(next.run(request).await)
}
