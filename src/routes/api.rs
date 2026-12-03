use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use serde_json::json;

use crate::http::guards::ApiTokens;
use crate::http::handlers::api::current_user;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route
        .middleware(Authenticate::via::<ApiTokens>())
        .middleware(Throttle::per_minute(60).bucket("api"))
        .group(|route| {
            route.get("/user", current_user::show);
        });

    route.fallback(async || laravel::abort(404));
}
