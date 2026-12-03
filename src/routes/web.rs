use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::head::{Head, Robots};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::admin::{self, users};
use crate::http::handlers::auth::{
    email_verification, email_verification_links, new_passwords, password_reset_links, registrations, sessions,
};
use crate::http::handlers::settings::{other_sessions, password, profile};
use crate::http::handlers::{dashboard, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route
            .get("/login", sessions::create)
            .with_head(Head::new().title("Log in"));
        route.post("/login", sessions::store);

        route
            .get("/register", registrations::create)
            .with_head(Head::new().title("Create an account"));
        route
            .post("/register", registrations::store)
            .middleware(Throttle::per_minute(10).bucket("registrations"));

        route
            .get("/forgot-password", password_reset_links::create)
            .with_head(Head::new().title("Forgot password"));
        route
            .post("/forgot-password", password_reset_links::store)
            .middleware(Throttle::per_minute(6).bucket("password-reset-links"));

        route
            .get("/reset-password/{token}", new_passwords::create)
            .with_head(Head::new().title("Reset password"));
        route.post("/reset-password", new_passwords::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route
            .get("/verify-email", email_verification::show)
            .with_head(Head::new().title("Verify email"));
        route
            .post("/verify-email", email_verification::store)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/verify-email/{id}/{hash}", email_verification_links::show)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));

        route.redirect("/settings", "/settings/profile");

        route.prefix("/settings").group(|route| {
            route
                .get("/profile", profile::edit)
                .with_head(Head::new().title("Profile"));
            route.patch("/profile", profile::update);
            route.delete("/profile", profile::destroy);

            route
                .get("/password", password::edit)
                .with_head(Head::new().title("Password"));
            route.put("/password", password::update);

            route.delete("/sessions", other_sessions::destroy);

            route
                .inertia("/appearance", "settings/Appearance")
                .with_head(Head::new().title("Appearance"));
        });

        route.middleware(RequireVerifiedEmail).group(|route| {
            route
                .get("/dashboard", dashboard::show)
                .with_head(Head::new().title("Dashboard"));

            route
                .with_head(Head::new().robots(Robots::None))
                .prefix("/admin")
                .group(|route| {
                    resource!(users).with_head(Head::new().title("Users"));
                });

            route
                .get("/admin", admin::dashboard::show)
                .with_head(Head::new().title("Admin").robots(Robots::None));
        });
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
