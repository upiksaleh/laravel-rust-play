use laravel::auth::Auth;
use laravel::prelude::*;

use crate::models::{Activity, ActivityEvent, User};

const SESSION_KEY: &str = "impersonator_id";

pub fn impersonator_id(session: &Session) -> Option<u64> {
    session.get(SESSION_KEY)
}

pub async fn start(auth: &Auth<User>, session: &Session, impersonator: &User, user: &User) -> laravel::Result<()> {
    auth.login(user).await?;
    session.put(SESSION_KEY, impersonator.id);

    Activity::record_by(impersonator, user, ActivityEvent::ImpersonationStarted).await?;

    Ok(())
}

/// Log the impersonator back into their own account, returning the user they impersonated.
pub async fn stop(auth: &Auth<User>, session: &Session) -> laravel::Result<Option<User>> {
    let Some(impersonator_id) = session.pull::<u64>(SESSION_KEY) else {
        return Ok(None);
    };

    let (Some(user), Some(impersonator)) = (auth.user().await?, User::find(impersonator_id).await?) else {
        auth.logout().await?;

        return Ok(None);
    };

    auth.login(&impersonator).await?;

    Activity::record_by(&impersonator, &user, ActivityEvent::ImpersonationEnded).await?;

    Ok(Some(user))
}
