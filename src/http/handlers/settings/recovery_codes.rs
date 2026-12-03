use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;

use crate::http::handlers::settings::two_factor::PasswordConfirmation;
use crate::models::User;
use crate::support::two_factor;

pub async fn store(
    Authenticated(mut user): Authenticated<User>,
    Valid(_): Valid<PasswordConfirmation>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(user.has_two_factor(), 409)?;

    let recovery_codes = two_factor::recovery_codes();

    update!(user {
        two_factor_recovery_codes: &recovery_codes
    })
    .await?;

    inertia::flash("recoveryCodes", recovery_codes)?;

    Ok(Redirect::back())
}
