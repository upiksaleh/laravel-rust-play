use laravel::auth::social::Provider;
use laravel::config::Section;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::config::auth::AuthFeatures;

#[middleware]
pub async fn ensure_two_factor_is_enabled(
    features: Section<AuthFeatures>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    laravel::abort_unless(features.two_factor, 404)?;

    Ok(next.run(request).await)
}

#[middleware]
pub async fn ensure_social_provider_is_offered(
    features: Section<AuthFeatures>,
    Params(provider): Params<Provider>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    laravel::abort_unless(features.offers(&provider), 404)?;

    Ok(next.run(request).await)
}
