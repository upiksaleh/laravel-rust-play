use laravel::console::{Console, command};
use laravel::model::update;

use crate::models::{Role, User};

/// Give an existing user the administrator role.
#[command("user:promote")]
async fn promote_user(
    /// The email address of the user to promote.
    email: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(mut user) = User::first_where(User::email.eq(email.to_lowercase())).await? else {
        console.error(format!("No user has the email address `{email}`."));

        return Ok(1);
    };

    update!(user { role: Role::Admin }).await?;

    console.success(format!("{} is now an administrator.", user.email));

    Ok(0)
}
