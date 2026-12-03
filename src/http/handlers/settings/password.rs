use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

use crate::models::{Activity, ActivityEvent, User};

#[laravel::input]
pub struct FirstPassword {
    #[validate(required, password, confirmed)]
    password: Password,
}

impl ValidatesRequest for FirstPassword {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let without_password = request.user::<User>().await?.is_some_and(|user| !user.has_password());

        Ok(without_password)
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct PasswordUpdate {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn edit() -> Page {
    inertia::render("settings/Password", ())
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    auth: Auth<User>,
    Valid(form): Valid<FirstPassword>,
) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    Activity::record(&user, ActivityEvent::PasswordChanged).await?;

    inertia::flash("toast", "Password set.")?;

    Ok(Redirect::back())
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    auth: Auth<User>,
    Valid(form): Valid<PasswordUpdate>,
) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    Activity::record(&user, ActivityEvent::PasswordChanged).await?;

    inertia::flash("toast", "Password updated. Your other sessions were logged out.")?;

    Ok(Redirect::back())
}
