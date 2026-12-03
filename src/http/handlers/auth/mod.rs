pub mod email_verification;
pub mod email_verification_links;
pub mod new_passwords;
pub mod password_reset_links;
pub mod registrations;
pub mod sessions;
pub mod social_logins;
pub mod two_factor_challenges;

use laravel::auth::Auth;
use laravel::prelude::*;

use crate::config::auth::AuthFeatures;
use crate::http::handlers::dashboard;
use crate::models::{Activity, ActivityEvent, User};

/// Where a suspended user lands when they try to log in, or are logged out.
pub fn account_suspended() -> Redirect {
    redirect!(sessions::create).with("status", "This account has been suspended.")
}

/// Log in a user whose identity is confirmed, asking for their two-factor code first when they use one.
async fn log_in(auth: &Auth<User>, session: &Session, user: &User, remember: bool) -> laravel::Result<Redirect> {
    if user.is_suspended() {
        return Ok(account_suspended());
    }

    if user.has_two_factor() && laravel::config().section::<AuthFeatures>().two_factor {
        session.put("login.id", user.id);
        session.put("login.remember", remember);

        return Ok(redirect!(two_factor_challenges::create));
    }

    complete_login(auth, user, remember).await
}

async fn complete_login(auth: &Auth<User>, user: &User, remember: bool) -> laravel::Result<Redirect> {
    auth.login(user).remember(remember).await?;

    Activity::record(user, ActivityEvent::LoggedIn).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}
