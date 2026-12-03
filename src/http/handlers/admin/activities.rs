use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Activity, User, UserPolicy};

#[laravel::query]
#[derive(Serialize)]
pub struct ActivityFilters {
    user: Option<u64>,
}

pub async fn index(admin: Authenticated<User>, Query(filters): Query<ActivityFilters>) -> laravel::Result<Page> {
    admin.authorize(UserPolicy::view_any, ()).await?;

    let activities = Activity::query()
        .with((Activity::user, Activity::causer))
        .when_some(filters.user, |query, user_id| {
            query.filter(Activity::user_id.eq(user_id))
        })
        .order_by(Activity::id.desc())
        .paginate(25)
        .await?
        .with_query_string();

    let subject = match filters.user {
        Some(user_id) => User::find(user_id).await?,
        None => None,
    };

    Ok(inertia::render(
        "admin/Activity",
        props! { activities, filters, subject },
    ))
}
