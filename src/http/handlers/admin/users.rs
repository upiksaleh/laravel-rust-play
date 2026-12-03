use laravel::db::Order;
use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

use crate::models::{Activity, ActivityEvent, Role, User, UserPolicy};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SortColumn {
    Name,
    Email,
    CreatedAt,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SortDirection {
    Asc,
    Desc,
}

#[laravel::query]
#[derive(Serialize)]
pub struct UserFilters {
    #[validate(max_length(100))]
    search: Option<String>,
    role: Option<Role>,
    sort: Option<SortColumn>,
    direction: Option<SortDirection>,
}

impl UserFilters {
    fn order(&self) -> Order {
        let ascending = matches!(self.direction, Some(SortDirection::Asc));

        match (self.sort.unwrap_or(SortColumn::CreatedAt), ascending) {
            (SortColumn::Name, true) => User::name.asc(),
            (SortColumn::Name, false) => User::name.desc(),
            (SortColumn::Email, true) => User::email.asc(),
            (SortColumn::Email, false) => User::email.desc(),
            (SortColumn::CreatedAt, true) => User::created_at.asc(),
            (SortColumn::CreatedAt, false) => User::created_at.desc(),
        }
    }
}

#[laravel::input(fills = User)]
#[validate(authorize(UserPolicy::create))]
pub struct NewUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required)]
    role: Role,
    #[fill(skip)]
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::input(fills = User)]
#[validate(authorize(UserPolicy::update, route("user")))]
pub struct UserUpdate {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = route("user")))]
    email: String,
    #[validate(required)]
    role: Role,
    #[fill(skip)]
    #[validate(password, confirmed)]
    password: Option<Password>,
}

pub async fn index(admin: Authenticated<User>, Query(filters): Query<UserFilters>) -> laravel::Result<Page> {
    admin.authorize(UserPolicy::view_any, ()).await?;

    let users = User::query()
        .when_some(filters.search.as_deref(), |query, search| {
            query.filter(User::name.contains(search) | User::email.contains(search))
        })
        .when_some(filters.role, |query, role| query.filter(User::role.eq(role)))
        .order_by(filters.order())
        .order_by(User::id.desc())
        .paginate(15)
        .await?
        .with_query_string();

    Ok(inertia::render("admin/users/Index", props! { users, filters }))
}

pub async fn create(admin: Authenticated<User>) -> laravel::Result<Page> {
    admin.authorize(UserPolicy::create, ()).await?;

    head::merge(Head::new().title("New user"));

    Ok(inertia::render("admin/users/Create", ()))
}

pub async fn store(Valid(input): Valid<NewUser>) -> laravel::Result<Redirect> {
    create!(User {
        password: &input.password,
        ..&input
    })
    .await?;

    inertia::flash("toast", "User created.")?;

    Ok(redirect!(index))
}

pub async fn edit(admin: Authenticated<User>, user: User) -> laravel::Result<Page> {
    admin.authorize(UserPolicy::update, &user).await?;

    let can_delete = admin.can(UserPolicy::delete, &user).await?;
    let can_suspend = admin.can(UserPolicy::suspend, &user).await?;
    let can_impersonate = admin.can(UserPolicy::impersonate, &user).await?;

    head::merge(Head::new().title(&user.name));

    Ok(inertia::render(
        "admin/users/Edit",
        props! {
            user,
            canDelete => can_delete,
            canSuspend => can_suspend,
            canImpersonate => can_impersonate,
        },
    ))
}

pub async fn update(
    Authenticated(admin): Authenticated<User>,
    mut user: User,
    Valid(input): Valid<UserUpdate>,
) -> laravel::Result<Redirect> {
    if admin.id == user.id && input.role != Role::Admin {
        invalid!(role => "You can't remove your own administrator role.");
    }

    let email_changed = input.email != user.email;

    let mut update = user.update().fill(&input);

    if let Some(password) = &input.password {
        update = update.password(password);
    }

    if email_changed {
        update = update.email_verified_at(None::<Timestamp>);
    }

    update.await?;

    if input.password.is_some() {
        Activity::record_by(&admin, &user, ActivityEvent::PasswordChanged).await?;
    }

    inertia::flash("toast", "User updated.")?;

    Ok(redirect!(index))
}

pub async fn destroy(admin: Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    admin.authorize(UserPolicy::delete, &user).await?;

    user.delete().await?;

    inertia::flash("toast", "User deleted.")?;

    Ok(redirect!(index))
}
