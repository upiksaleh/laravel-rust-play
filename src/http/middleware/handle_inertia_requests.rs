use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::models::{User, UserPolicy};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let can_manage_users = request.can(UserPolicy::view_any, ()).await?;

        Ok(props! {
            name => laravel::config().app.name.clone(),
            "auth.user" => user,
            "auth.can.manageUsers" => can_manage_users,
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
