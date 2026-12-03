use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::User;

#[laravel::input(fills = User)]
#[validate(authenticated)]
pub struct ProfileUpdate {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AccountDeletion {
    #[validate(required, current_password)]
    password: Password,
}

pub async fn edit() -> Page {
    inertia::render("settings/Profile", ())
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    verification: EmailVerification<User>,
    Valid(input): Valid<ProfileUpdate>,
) -> laravel::Result<Redirect> {
    let email_changed = input.email != user.email;

    let mut update = user.update().fill(&input);

    if email_changed {
        update = update.email_verified_at(None::<Timestamp>);
    }

    update.await?;

    if email_changed {
        verification.send_link(&user).await?;
    }

    inertia::flash("toast", "Profile updated.")?;

    Ok(Redirect::back())
}

pub async fn destroy(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
    Valid(_): Valid<AccountDeletion>,
) -> laravel::Result<Redirect> {
    auth.logout().await?;

    user.delete().await?;

    inertia::clear_history()?;

    Ok(Redirect::to("/"))
}
