use laravel::auth::Auth;
use laravel::config::Section;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::config::auth::AuthFeatures;
use crate::models::{Activity, ActivityEvent, User};
use crate::support::impersonation;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create(features: Section<AuthFeatures>) -> Page {
    inertia::render("auth/Login", props! { socialProviders => &features.social_providers })
}

pub async fn store(auth: Auth<User>, session: Session, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email, login.request().ip());

    if let Err(throttled) = rate_limit::check(&key, limit).await? {
        let seconds = throttled.retry_after().as_secs().max(1);

        invalid!(email => format!("Too many login attempts. Try again in {seconds} seconds."));
    }

    let Some(user) = auth.validate(&login.email, &login.password).await? else {
        rate_limit::hit(&key, limit).await?;

        if let Some(user) = User::first_where(User::email.eq(&login.email)).await? {
            Activity::record(&user, ActivityEvent::LoginFailed).await?;
        }

        invalid!(email => "These credentials do not match our records.");
    };

    rate_limit::clear(&key).await?;

    super::log_in(&auth, &session, &user, login.remember).await
}

pub async fn destroy(auth: Auth<User>, session: Session) -> laravel::Result<Redirect> {
    // An impersonating administrator logs out of their own account, leaving the user's remember cookies alone...
    impersonation::stop(&auth, &session).await?;

    if let Some(user) = auth.user().await? {
        Activity::record(&user, ActivityEvent::LoggedOut).await?;
    }

    auth.logout().await?;

    inertia::clear_history()?;

    Ok(Redirect::to("/"))
}
