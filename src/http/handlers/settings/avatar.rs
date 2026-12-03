use laravel::http::UploadedFile;
use laravel::inertia;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct AvatarUpload {
    #[validate(required, image, max_kilobytes(2048))]
    avatar: UploadedFile,
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<AvatarUpload>,
) -> laravel::Result<Redirect> {
    let path = input.avatar.store("avatars").disk("public").await?;

    user.update().avatar_path(path).await?;

    inertia::flash("toast", "Avatar updated.")?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    user.update().avatar_path(None::<String>).await?;

    inertia::flash("toast", "Avatar removed.")?;

    Ok(Redirect::back())
}
