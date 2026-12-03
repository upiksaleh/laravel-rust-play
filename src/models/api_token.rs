use laravel::auth::{Access, policy};
use laravel::model::{create, model};
use laravel::prelude::*;
use laravel::str;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

use crate::models::User;

#[model]
pub struct ApiToken {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    #[serde(skip)]
    pub token: String,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ApiToken {
    /// Stores only a hash, so the returned plain-text token is the one chance to show it.
    pub async fn issue(user: &User, name: &str, expires_at: Option<Timestamp>) -> laravel::Result<(Self, String)> {
        let plain_text = str::random(40);

        let token = create!(ApiToken {
            user_id: user.id,
            name,
            token: hash(&plain_text),
            expires_at,
        })
        .await?;

        Ok((token, plain_text))
    }

    pub async fn find_by_plain_text(plain_text: &str) -> laravel::Result<Option<Self>> {
        Self::first_where(Self::token.eq(hash(plain_text))).await
    }

    pub fn is_expired(&self) -> bool {
        self.expires_at.is_some_and(|expires_at| expires_at.is_past())
    }
}

fn hash(plain_text: &str) -> String {
    hex::encode(Sha256::digest(plain_text))
}

pub struct ApiTokenPolicy;

#[policy]
impl ApiTokenPolicy {
    pub fn delete(user: &User, token: &ApiToken) -> Access {
        if user.id == token.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
