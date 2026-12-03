use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::head::{Head, Robots};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::admin::{self, impersonations, user_suspensions, users};
use crate::http::handlers::auth::{
    email_verification, email_verification_links, new_passwords, password_reset_links, registrations, sessions,
    social_logins, two_factor_challenges,
};
use crate::http::handlers::settings::{
    activities, api_tokens, avatar, browser_sessions, other_sessions, password, profile, recovery_codes, two_factor,
    two_factor_confirmations,
};
use crate::http::handlers::{dashboard, welcome};
use crate::http::middleware::{ensure_social_provider_is_offered, ensure_two_factor_is_enabled};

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

        route.middleware(ensure_two_factor_is_enabled).group(|route| {
            route
                .get("/two-factor-challenge", two_factor_challenges::create)
                .with_head(Head::new().title("Two-factor authentication"));
            route
                .post("/two-factor-challenge", two_factor_challenges::store)
                .middleware(Throttle::per_minute(5).bucket("two-factor-challenges"));
        });

        route.middleware(ensure_social_provider_is_offered).group(|route| {
            route.get("/auth/{provider}/redirect", social_logins::create);
            route.get("/auth/{provider}/callback", social_logins::store);
        });
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
        route.delete("/impersonation", impersonations::destroy);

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

            route.put("/avatar", avatar::update);
            route.delete("/avatar", avatar::destroy);

            route
                .get("/password", password::edit)
                .with_head(Head::new().title("Password"));
            route.post("/password", password::store);
            route.put("/password", password::update);

            route
                .get("/sessions", browser_sessions::index)
                .with_head(Head::new().title("Sessions"));
            route.delete("/sessions", other_sessions::destroy);
            route.delete("/sessions/{session}", browser_sessions::destroy);

            route
                .get("/activity", activities::index)
                .with_head(Head::new().title("Activity"));

            route.middleware(ensure_two_factor_is_enabled).group(|route| {
                route
                    .get("/two-factor", two_factor::edit)
                    .with_head(Head::new().title("Two-factor authentication"));
                route.post("/two-factor", two_factor::store);
                route.delete("/two-factor", two_factor::destroy);
                route.post("/two-factor/confirmation", two_factor_confirmations::store);
                route.post("/two-factor/recovery-codes", recovery_codes::store);
            });

            route
                .get("/api-tokens", api_tokens::index)
                .with_head(Head::new().title("API tokens"));
            route.post("/api-tokens", api_tokens::store);
            route.delete("/api-tokens/{api_token}", api_tokens::destroy);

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

                    route.post("/users/{user}/suspension", user_suspensions::store);
                    route.delete("/users/{user}/suspension", user_suspensions::destroy);
                    route.post("/users/{user}/impersonation", impersonations::store);

                    route
                        .get("/activity", admin::activities::index)
                        .with_head(Head::new().title("Activity"));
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
