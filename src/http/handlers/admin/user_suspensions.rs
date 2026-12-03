use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{Activity, ActivityEvent, User, UserPolicy};

pub async fn store(admin: Authenticated<User>, mut user: User) -> laravel::Result<Redirect> {
    admin.authorize(UserPolicy::suspend, &user).await?;
    laravel::abort_if(user.is_suspended(), 409)?;

    update!(user {
        suspended_at: laravel::now()
    })
    .await?;

    Activity::record_by(&admin, &user, ActivityEvent::Suspended).await?;

    inertia::flash("toast", "User suspended.")?;

    Ok(Redirect::back())
}

pub async fn destroy(admin: Authenticated<User>, mut user: User) -> laravel::Result<Redirect> {
    admin.authorize(UserPolicy::suspend, &user).await?;
    laravel::abort_unless(user.is_suspended(), 409)?;

    update!(user {
        suspended_at: None::<Timestamp>
    })
    .await?;

    Activity::record_by(&admin, &user, ActivityEvent::Unsuspended).await?;

    inertia::flash("toast", "User unsuspended.")?;

    Ok(Redirect::back())
}
