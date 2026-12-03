use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Activity, ActivityEvent, ApiToken, ApiTokenPolicy, User};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Expiration {
    SevenDays,
    ThirtyDays,
    NinetyDays,
    OneYear,
    Never,
}

impl Expiration {
    fn expires_at(self) -> Option<Timestamp> {
        let days = match self {
            Self::SevenDays => 7,
            Self::ThirtyDays => 30,
            Self::NinetyDays => 90,
            Self::OneYear => 365,
            Self::Never => return None,
        };

        Some(laravel::now().timestamp().plus(days.days()))
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewApiToken {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required)]
    expiration: Expiration,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let tokens = ApiToken::query()
        .filter(ApiToken::user_id.eq(user.id))
        .order_by(ApiToken::id.desc())
        .get()
        .await?;

    Ok(inertia::render("settings/ApiTokens", props! { tokens }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewApiToken>,
) -> laravel::Result<Redirect> {
    let (_, plain_text) = ApiToken::issue(&user, &input.name, input.expiration.expires_at()).await?;

    Activity::record(&user, ActivityEvent::ApiTokenCreated).await?;

    inertia::flash("apiToken", plain_text)?;

    Ok(redirect!(index))
}

pub async fn destroy(user: Authenticated<User>, token: ApiToken) -> laravel::Result<Redirect> {
    user.authorize(ApiTokenPolicy::delete, &token).await?;

    token.delete().await?;

    Activity::record(&user, ActivityEvent::ApiTokenDeleted).await?;

    inertia::flash("toast", "API token deleted.")?;

    Ok(redirect!(index))
}
