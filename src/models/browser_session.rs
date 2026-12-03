use laravel::model::model;
use laravel::time::Timestamp;
use serde::Serializer;
use sha2::{Digest, Sha256};

use crate::models::User;

/// A row of the `database` session driver's table: one signed-in browser or device.
#[model(table = "sessions")]
pub struct BrowserSession {
    #[serde(serialize_with = "serialize_handle")]
    pub id: String,
    pub user_id: Option<u64>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub last_activity: Timestamp,
}

impl BrowserSession {
    pub async fn active_for(user: &User) -> laravel::Result<Vec<Self>> {
        let idle_since = laravel::now().timestamp() - *laravel::config().session.lifetime;

        Self::query()
            .filter(Self::user_id.eq(user.id) & Self::last_activity.ge(idle_since))
            .order_by(Self::last_activity.desc())
            .get()
            .await
    }

    /// A session ID is a credential, so pages and URLs name a session by a hash of its ID instead.
    pub fn handle(id: &str) -> String {
        hex::encode(Sha256::digest(id))
    }
}

fn serialize_handle<S: Serializer>(id: &str, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&BrowserSession::handle(id))
}
