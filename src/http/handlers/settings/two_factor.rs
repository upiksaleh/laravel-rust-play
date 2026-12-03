use laravel::crypt::Encrypted;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;

use crate::models::{Activity, ActivityEvent, User};
use crate::support::two_factor;

#[laravel::input]
#[validate(authenticated)]
pub struct PasswordConfirmation {
    #[validate(required, current_password)]
    password: Password,
}

pub async fn edit(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let setup = match (&user.two_factor_secret, user.has_two_factor()) {
        (Some(secret), false) => Some(json!({
            "secret": secret.as_str(),
            "qrCodeSvg": two_factor::qr_code_svg(secret, &user.email)?,
        })),
        _ => None,
    };

    Ok(inertia::render(
        "settings/TwoFactor",
        props! {
            enabled => user.has_two_factor(),
            setup,
            recoveryCodesLeft => user.two_factor_recovery_codes.as_ref().map_or(0, |codes| codes.len()),
        },
    ))
}

pub async fn store(
    Authenticated(mut user): Authenticated<User>,
    Valid(_): Valid<PasswordConfirmation>,
) -> laravel::Result<Redirect> {
    laravel::abort_if(user.has_two_factor(), 409)?;

    update!(user {
        two_factor_secret: two_factor::generate_secret()
    })
    .await?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(mut user): Authenticated<User>,
    Valid(_): Valid<PasswordConfirmation>,
) -> laravel::Result<Redirect> {
    update!(user {
        two_factor_secret: None::<Encrypted<String>>,
        two_factor_recovery_codes: None::<Encrypted<Vec<String>>>,
        two_factor_confirmed_at: None::<Timestamp>,
    })
    .await?;

    Activity::record(&user, ActivityEvent::TwoFactorDisabled).await?;

    inertia::flash("toast", "Two-factor authentication turned off.")?;

    Ok(Redirect::back())
}
