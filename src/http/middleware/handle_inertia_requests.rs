use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::config::auth::AuthFeatures;
use crate::models::{User, UserPolicy};
use crate::support::impersonation;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let can_manage_users = request.can(UserPolicy::view_any, ()).await?;
        let has_password = user.as_ref().is_some_and(User::has_password);
        let impersonating = request
            .session()
            .ok()
            .and_then(impersonation::impersonator_id)
            .is_some();

        Ok(props! {
            name => laravel::config().app.name.clone(),
            "auth.user" => user,
            "auth.hasPassword" => has_password,
            "auth.impersonating" => impersonating,
            "auth.can.manageUsers" => can_manage_users,
            "features.twoFactor" => laravel::config().section::<AuthFeatures>().two_factor,
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            sidebarOpen => request.cookie("sidebar_state").is_none_or(|state| state != "false"),
        })
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
