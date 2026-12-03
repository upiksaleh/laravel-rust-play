use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::hash::PasswordHash;
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::http::handlers::auth::sessions;
use crate::models::User;

pub async fn create(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    social::redirect(provider)
}

pub async fn store(
    auth: Auth<User>,
    session: Session,
    Params(provider): Params<Provider>,
) -> laravel::Result<Redirect> {
    let profile = match social::user(provider).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => return Ok(redirect!(sessions::create)),
        Err(error) => return Err(error.into()),
    };

    let Some(user) = find_or_create_user(&profile).await? else {
        return Ok(
            redirect!(sessions::create).with("status", "We couldn't confirm your email address with that provider.")
        );
    };

    super::log_in(&auth, &session, &user, true).await
}

async fn find_or_create_user(profile: &social::User) -> laravel::Result<Option<User>> {
    let linked = User::first_where(User::provider.eq(&profile.provider) & User::provider_id.eq(&profile.id)).await?;

    if linked.is_some() {
        return Ok(linked);
    }

    let Some(email) = profile.verified_email() else {
        return Ok(None);
    };
    let email = email.to_lowercase();

    if let Some(mut user) = User::first_where(User::email.eq(&email)).await? {
        // Someone may have registered this address before proving they own it, so their password can't be trusted...
        if user.email_verified_at.is_none() {
            update!(user {
                password: None::<PasswordHash>,
                email_verified_at: laravel::now()
            })
            .await?;
        }

        if user.provider.is_none() {
            update!(user {
                provider: &profile.provider,
                provider_id: &profile.id
            })
            .await?;
        }

        return Ok(Some(user));
    }

    let user = create!(User {
        name: profile.name.as_deref().unwrap_or(&email),
        email: &email,
        email_verified_at: laravel::now(),
        provider: &profile.provider,
        provider_id: &profile.id,
    })
    .await?;

    Ok(Some(user))
}
