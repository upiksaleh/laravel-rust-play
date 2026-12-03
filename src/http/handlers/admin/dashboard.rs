use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Role, User, UserPolicy};

#[derive(Serialize)]
pub struct UserStats {
    total: u64,
    new_this_week: u64,
    unverified: u64,
    admins: u64,
}

pub async fn show(admin: Authenticated<User>) -> laravel::Result<Page> {
    admin.authorize(UserPolicy::view_any, ()).await?;

    let week_ago = laravel::now().minus(7.days()).timestamp();

    let stats = UserStats {
        total: User::query().count().await?,
        new_this_week: User::query().filter(User::created_at.ge(week_ago)).count().await?,
        unverified: User::query().filter(User::email_verified_at.is_null()).count().await?,
        admins: User::query().filter(User::role.eq(Role::Admin)).count().await?,
    };

    let recent_users = User::query()
        .latest(User::created_at)
        .order_by(User::id.desc())
        .limit(5)
        .get()
        .await?;

    Ok(inertia::render(
        "admin/Dashboard",
        props! { stats, recentUsers => recent_users },
    ))
}
