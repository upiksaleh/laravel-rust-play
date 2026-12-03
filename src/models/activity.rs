use std::net::IpAddr;

use laravel::context;
use laravel::model::{BelongsTo, create, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ActivityEvent {
    LoggedIn,
    LoginFailed,
    LoggedOut,
    PasswordChanged,
    TwoFactorEnabled,
    TwoFactorDisabled,
    ApiTokenCreated,
    ApiTokenDeleted,
    SessionRevoked,
    OtherSessionsLoggedOut,
    Suspended,
    Unsuspended,
    ImpersonationStarted,
    ImpersonationEnded,
}

/// A security-relevant event on a user's account. `causer_id` is set when someone else, such as
/// an administrator, acted on the account.
#[model]
pub struct Activity {
    pub id: u64,
    pub user_id: u64,
    pub causer_id: Option<u64>,
    pub event: ActivityEvent,
    pub ip_address: Option<IpAddr>,
    pub user_agent: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub causer: BelongsTo<Option<User>>,
}

impl Activity {
    pub async fn record(user: &User, event: ActivityEvent) -> laravel::Result<Self> {
        Self::log(user, None, event).await
    }

    pub async fn record_by(causer: &User, user: &User, event: ActivityEvent) -> laravel::Result<Self> {
        Self::log(user, Some(causer.id), event).await
    }

    async fn log(user: &User, causer_id: Option<u64>, event: ActivityEvent) -> laravel::Result<Self> {
        let origin = ActivityOrigin::current();

        create!(Activity {
            user_id: user.id,
            causer_id: causer_id.or(origin.impersonator_id),
            event,
            ip_address: origin.ip_address,
            user_agent: origin.user_agent,
        })
        .await
    }
}

/// Where the current request came from, and the administrator behind it while they impersonate
/// someone. The `add_activity_origin` middleware remembers it for each web request.
#[derive(Default, Serialize, Deserialize)]
pub struct ActivityOrigin {
    pub ip_address: Option<IpAddr>,
    pub user_agent: Option<String>,
    pub impersonator_id: Option<u64>,
}

impl ActivityOrigin {
    const KEY: &str = "activity_origin";

    pub fn remember(self) {
        context::add_hidden(Self::KEY, self);
    }

    fn current() -> Self {
        context::get_hidden(Self::KEY).unwrap_or_default()
    }
}
