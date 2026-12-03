mod accounts;
mod auth_features;
mod handle_inertia_requests;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use accounts::{add_activity_origin, log_out_suspended_users};
pub use auth_features::{ensure_social_provider_is_offered, ensure_two_factor_is_enabled};
pub use handle_inertia_requests::HandleInertiaRequests;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}
