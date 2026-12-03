use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Activity, ActivityEvent, User};
use crate::support::two_factor;

#[laravel::input]
#[validate(authenticated)]
pub struct TwoFactorConfirmation {
    #[validate(required)]
    code: String,
}

pub async fn store(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<TwoFactorConfirmation>,
) -> laravel::Result<Redirect> {
    laravel::abort_if(user.two_factor_secret.is_none() || user.has_two_factor(), 409)?;

    if !user.verify_two_factor_code(&form.code).await? {
        invalid!(code => "The code is invalid.");
    }

    let recovery_codes = two_factor::recovery_codes();

    update!(user {
        two_factor_recovery_codes: &recovery_codes,
        two_factor_confirmed_at: laravel::now(),
    })
    .await?;

    Activity::record(&user, ActivityEvent::TwoFactorEnabled).await?;

    inertia::flash("recoveryCodes", recovery_codes)?;

    Ok(Redirect::back())
}
