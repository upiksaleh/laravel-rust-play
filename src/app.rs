use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::{Application, inertia, model};

use crate::config::proxies::Proxies;
use crate::http::middleware::{
    HandleInertiaRequests, add_activity_origin, example_middleware, log_out_suspended_users,
};
use crate::models::User;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            middleware.replace(EncryptCookies::except(["sidebar_state"]));

            // An empty list keeps the framework's default, which trusts every proxy on Laravel Cloud...
            let proxies = &config.section::<Proxies>().trusted;
            if !proxies.is_empty() {
                middleware.trust_proxies(proxies);
            }

            middleware.web(|web| {
                web.append(add_activity_origin)
                    .append(log_out_suspended_users)
                    .append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
        .with_errors(|errors, _| {
            errors.respond(|response, _error, request| {
                if response.status() == 419 && request.header("X-Inertia").is_some() {
                    return Redirect::back()
                        .status(303)
                        .with("status", "The page expired. Please try again.")
                        .into_response();
                }

                response
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
