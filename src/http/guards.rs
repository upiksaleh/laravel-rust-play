use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::models::{ApiToken, User};

#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(plain_text) = request.bearer_token() else {
            return Ok(None);
        };

        let Some(mut token) = ApiToken::find_by_plain_text(plain_text).await? else {
            return Ok(None);
        };

        if token.is_expired() {
            return Ok(None);
        }

        token.update().last_used_at(laravel::now()).await?;

        let user = User::find(token.user_id).await?;

        Ok(user.filter(|user| !user.is_suspended()))
    }
}
