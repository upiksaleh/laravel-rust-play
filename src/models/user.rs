use laravel::auth::social::Provider;
use laravel::auth::{Access, Authenticatable, MustVerifyEmail, RememberToken, policy};
use laravel::cache;
use laravel::crypt::Encrypted;
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize, Serializer};

use crate::support::two_factor;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Admin,
    Member,
}

#[model]
#[derive(Authenticatable, MustVerifyEmail)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: Option<PasswordHash>,
    #[default]
    pub role: Role,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[serde(skip)]
    pub two_factor_secret: Option<Encrypted<String>>,
    #[serde(skip)]
    pub two_factor_recovery_codes: Option<Encrypted<Vec<String>>>,
    pub two_factor_confirmed_at: Option<Timestamp>,
    pub provider: Option<Provider>,
    #[serde(skip)]
    pub provider_id: Option<String>,
    #[serde(rename = "avatar_url", serialize_with = "serialize_avatar_url")]
    pub avatar_path: Option<String>,
    pub suspended_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    pub fn is_admin(&self) -> bool {
        self.role == Role::Admin
    }

    pub fn has_password(&self) -> bool {
        self.password.is_some()
    }

    pub fn has_two_factor(&self) -> bool {
        self.two_factor_confirmed_at.is_some()
    }

    pub fn is_suspended(&self) -> bool {
        self.suspended_at.is_some()
    }

    pub async fn verify_two_factor_code(&self, code: &str) -> laravel::Result<bool> {
        let Some(step) = self
            .two_factor_secret
            .as_ref()
            .and_then(|secret| two_factor::verify(secret, code))
        else {
            return Ok(false);
        };

        // A code stays valid for its whole time window, so remember each step to stop replays...
        cache::add(&format!("two-factor:{}:{step}", self.id), true, 2.minutes()).await
    }

    pub async fn redeem_recovery_code(&mut self, code: &str) -> laravel::Result<bool> {
        let Some(codes) = &self.two_factor_recovery_codes else {
            return Ok(false);
        };

        let remaining: Vec<String> = codes.iter().filter(|known| *known != code).cloned().collect();

        if remaining.len() == codes.len() {
            return Ok(false);
        }

        self.update().two_factor_recovery_codes(remaining).await?;

        Ok(true)
    }
}

// Avatars live on the public disk, which Laravel serves from `/storage`...
fn serialize_avatar_url<S: Serializer>(path: &Option<String>, serializer: S) -> Result<S::Ok, S::Error> {
    path.as_ref()
        .map(|path| format!("/storage/{path}"))
        .serialize(serializer)
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn view_any(user: &User) -> bool {
        user.is_admin()
    }

    pub fn create(user: &User) -> bool {
        user.is_admin()
    }

    pub fn update(user: &User, _target: &User) -> bool {
        user.is_admin()
    }

    pub fn delete(user: &User, target: &User) -> Access {
        if !user.is_admin() {
            Access::deny("This action is unauthorized.")
        } else if user.id == target.id {
            Access::deny("You can't delete your own account from the admin area.")
        } else {
            Access::allow()
        }
    }

    pub fn suspend(user: &User, target: &User) -> Access {
        if !user.is_admin() {
            Access::deny("This action is unauthorized.")
        } else if user.id == target.id {
            Access::deny("You can't suspend your own account.")
        } else {
            Access::allow()
        }
    }

    pub fn impersonate(user: &User, target: &User) -> Access {
        if !user.is_admin() {
            Access::deny("This action is unauthorized.")
        } else if user.id == target.id {
            Access::deny("You can't impersonate yourself.")
        } else if target.is_admin() {
            Access::deny("You can't impersonate another administrator.")
        } else if target.is_suspended() {
            Access::deny("You can't impersonate a suspended user.")
        } else {
            Access::allow()
        }
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| user.role(Role::Admin))
    }

    pub fn suspended(self) -> Self {
        self.state(|user, _| user.suspended_at(laravel::now()))
    }

    pub fn with_two_factor(self) -> Self {
        self.state(|user, _| {
            user.two_factor_secret(two_factor::generate_secret())
                .two_factor_recovery_codes(two_factor::recovery_codes())
                .two_factor_confirmed_at(laravel::now())
        })
    }
}
