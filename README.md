# laravel-rust-play

A starter application for [Laravel for Rust](https://laravel.com/rust/docs) with authentication, account settings, and a small admin area already built. The frontend uses Inertia, React, TypeScript, Tailwind, and [shadcn/ui](https://ui.shadcn.com).

> Laravel for Rust is in beta. Releases before 1.0 may change APIs, so this project may need updates when you upgrade `laravel-rust`.

## Features

- Log in, register, log out, and "remember me", with throttled login attempts
- Password reset and email verification
- Two-factor authentication with an authenticator app, plus one-time recovery codes
- Log in with Google, GitHub, or Microsoft
- API tokens for the JSON API, with optional expiration
- Settings for profile, avatar, password, deleting the account, and light or dark appearance
- A list of signed-in devices, where users log out one device or all the others
- A security activity log of logins, failed logins, and security changes, for each user and for administrators
- A sidebar layout with breadcrumbs, toasts, and a persisted collapsed state
- Admin area for administrators: user statistics and user management with search, role filter, sorting, and pagination
- Suspending users, and impersonating members to see the app as they do
- Roles stored on the `users` table and enforced by `UserPolicy`
- Feature tests for every route

## Requirements

- Rust 1.99 or later
- Node.js 22.18+ or 24.11+
- PostgreSQL (SQLite and MySQL also work, see the [installation guide](https://laravel.com/rust/docs/installation#databases-and-migrations))
- The [Laravel CLI](https://laravel.com/rust/docs/installation#installing-the-laravel-cli), or use `cargo run --` in place of `laravel`

## Getting started

```shell
cp .env.example .env
laravel key:generate
npm install
laravel migrate --seed
laravel dev
```

Open http://127.0.0.1:8000 and log in as `test@example.com` with the password `password`. The seeder makes this user an administrator and adds 24 sample members.

New sign-ups get the `member` role. To make an existing user an administrator:

```shell
laravel user:promote someone@example.com
```

With the default `MAIL_MAILER=log`, verification and password reset emails are written to the log output of `laravel dev` instead of being sent. Set up [a mailer](https://laravel.com/rust/docs/mail) before deploying.

## Two-factor authentication and social login

Both features are switched on and off in `.env`:

```ini
TWO_FACTOR_ENABLED=true
SOCIAL_LOGIN_PROVIDERS=google,github
```

With `TWO_FACTOR_ENABLED=true`, users can turn on two-factor authentication under **Settings → Two-factor**. Setting it to `false` hides that page and skips the code at login, including for users who already set it up.

`SOCIAL_LOGIN_PROVIDERS` lists the providers shown on the login and register pages: `google`, `github`, and `microsoft`. Leave it empty to turn social login off. Each provider also needs the client ID and secret from its developer console, such as `GITHUB_CLIENT_ID` and `GITHUB_CLIENT_SECRET`, with `http://localhost:8000/auth/github/callback` as the callback URL. The [social login guide](https://laravel.com/rust/docs/social-login#configuration) explains how to create these.

Users who sign up through a provider have no password. They can set one under **Settings → Password**. They need a password before they can delete their account, log out other sessions, or manage two-factor authentication.

## API tokens

Users create tokens under **Settings → API tokens**. Each token is shown once, then only its SHA-256 hash is stored. A token can expire after 7, 30, or 90 days, after a year, or never.

Send the token in the `Authorization` header:

```shell
curl -H "Accept: application/json" -H "Authorization: Bearer <token>" http://127.0.0.1:8000/api/user
```

Add routes inside the `Authenticate::via::<ApiTokens>()` group in `src/routes/api.rs` to protect them with tokens. Handlers in that group read the user with `Authenticated<User>`, as web handlers do. Each user gets 60 requests per minute across those routes.

## Avatars

Users upload an avatar under **Settings → Profile**. The image must be a JPEG, PNG, GIF, BMP, or WebP file of up to 2 MB. It is stored on the `public` disk under `avatars/` with a random name, and served from `/storage`. Replacing or removing an avatar, or deleting the user, deletes the old file.

If you move the `public` disk to a bucket, change `serialize_avatar_url` in `src/models/user.rs` to build the bucket's URL.

## Sessions and activity

**Settings → Sessions** lists the browsers and devices signed in to the account, read from the `sessions` table. It needs the default `SESSION_DRIVER=database`. Pages and URLs name each session by a SHA-256 hash of its ID, because the ID itself is a credential. Logging out one device also clears the user's remember token, so a "remember me" cookie can't sign that device back in. Other devices stay signed in but must log in again once their session expires.

Logins, failed logins, password changes, two-factor changes, API token changes, and session logouts are stored in the `activities` table with the IP address and user agent. Users see what they did themselves under **Settings → Activity**. Administrators see every entry under **Administration → Activity**, including the actions they took on other accounts. Record a new kind of entry by adding a variant to `ActivityEvent` and calling `Activity::record` from the handler. Entries are kept until the user is deleted.

## Suspending and impersonating users

Administrators suspend a user from the user's edit page. A suspended user can't log in, is logged out on their next request, and their API tokens stop working. Lifting the suspension restores access without changing anything else.

Administrators can also impersonate a member from the same page to see the app as that member does. A banner shows while impersonating, with a button to return to the administrator's account. Administrators can't impersonate other administrators or suspended users. Starting and stopping, and every action taken while impersonating, appear in the activity log under the administrator's name.

## Testing

The Rust tests need the PostgreSQL database from `DATABASE_URL`, and each test runs on its own copy of it.

```shell
cargo test
cargo clippy --all-targets -- -D warnings
npm run types:check
npm run check
```

## Where things live

| Path | Contents |
| --- | --- |
| `src/routes/web.rs` | Every web route and the middleware that guards it |
| `src/http/handlers/auth/` | Login, registration, password reset, email verification, the two-factor challenge, and social login |
| `src/http/handlers/settings/` | Profile, avatar, password, other-session, two-factor, and API token handlers |
| `src/config/auth.rs` | The `TWO_FACTOR_ENABLED` and `SOCIAL_LOGIN_PROVIDERS` settings |
| `src/support/two_factor.rs` | Authenticator secrets, codes, QR codes, and recovery codes |
| `src/routes/api.rs` | API routes, guarded by API tokens |
| `src/http/guards.rs` | The `ApiTokens` guard that reads `Authorization: Bearer` tokens |
| `src/models/api_token.rs` | `ApiToken` and `ApiTokenPolicy` |
| `src/http/handlers/admin/` | Admin overview and user management |
| `src/models/user.rs` | `User`, `Role`, `UserPolicy`, and `UserFactory` |
| `src/listeners/mod.rs` | Deletes avatar files that are replaced, removed, or belong to a deleted user |
| `src/console/promote_user.rs` | The `user:promote` command |
| `resources/js/pages/` | Inertia pages, grouped as `auth/`, `settings/`, and `admin/` |
| `resources/js/layouts/` | App, auth, and settings layouts. `resources/js/app.tsx` picks one by page name |
| `resources/js/components/ui/` | shadcn/ui components. Add more with `npx shadcn@latest add <component>` |
| `tests/` | Feature tests |

## License

Released under the [MIT license](LICENSE.md).
