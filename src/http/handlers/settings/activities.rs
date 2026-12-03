use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Activity, User};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    // Actions an administrator took on the account stay in the admin audit log...
    let activities = Activity::query()
        .filter(Activity::user_id.eq(user.id) & Activity::causer_id.is_null())
        .order_by(Activity::id.desc())
        .paginate(20)
        .await?;

    Ok(inertia::render("settings/Activity", props! { activities }))
}
