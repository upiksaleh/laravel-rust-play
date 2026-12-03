use laravel::auth::Auth;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::auth::sessions;
use crate::models::{Activity, ActivityEvent, User};

#[laravel::input]
#[validate(anyone)]
pub struct TwoFactorChallenge {
    #[validate(required_without(recovery_code))]
    code: Option<String>,
    recovery_code: Option<String>,
}

pub async fn create(session: Session) -> Result<Page, Redirect> {
    if !session.has("login.id") {
        return Err(redirect!(sessions::create));
    }

    Ok(inertia::render("auth/TwoFactorChallenge", ()))
}

pub async fn store(
    auth: Auth<User>,
    session: Session,
    Valid(form): Valid<TwoFactorChallenge>,
) -> laravel::Result<Redirect> {
    let Some(mut user) = pending_user(&session).await? else {
        return Ok(redirect!(sessions::create));
    };

    let verified = match &form.recovery_code {
        Some(recovery_code) => user.redeem_recovery_code(recovery_code).await?,
        None => {
            user.verify_two_factor_code(form.code.as_deref().unwrap_or_default())
                .await?
        }
    };

    if !verified {
        Activity::record(&user, ActivityEvent::LoginFailed).await?;

        match form.recovery_code {
            Some(_) => invalid!(recovery_code => "The recovery code is invalid."),
            None => invalid!(code => "The code is invalid."),
        }
    }

    let remember = session.pull("login.remember").unwrap_or(false);
    session.forget("login.id");

    super::complete_login(&auth, &user, remember).await
}

async fn pending_user(session: &Session) -> laravel::Result<Option<User>> {
    let Some(id) = session.get::<u64>("login.id") else {
        return Ok(None);
    };

    User::find(id).await
}
