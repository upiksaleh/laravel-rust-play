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
use crate::models::User;

/// Log in a user whose identity is confirmed, asking for their two-factor code first when they use one.
async fn log_in(auth: &Auth<User>, session: &Session, user: &User, remember: bool) -> laravel::Result<Redirect> {
    if user.has_two_factor() && laravel::config().section::<AuthFeatures>().two_factor {
        session.put("login.id", user.id);
        session.put("login.remember", remember);

        return Ok(redirect!(two_factor_challenges::create));
    }

    auth.login(user).remember(remember).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}
