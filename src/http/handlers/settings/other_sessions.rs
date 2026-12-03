use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia;
use laravel::prelude::*;

use crate::models::{Activity, ActivityEvent, User};

#[laravel::input]
#[validate(authenticated)]
pub struct LogoutOtherSessions {
    #[validate(required, current_password)]
    password: Password,
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    auth: Auth<User>,
    Valid(form): Valid<LogoutOtherSessions>,
) -> laravel::Result<Redirect> {
    // Rehashing the same password changes the session fingerprint, which signs out every other device...
    auth.update_password(&form.password).await?;

    Activity::record(&user, ActivityEvent::OtherSessionsLoggedOut).await?;

    inertia::flash("toast", "You're logged out on your other devices.")?;

    Ok(Redirect::back())
}
