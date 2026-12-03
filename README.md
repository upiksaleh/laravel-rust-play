# laravel-rust-play

A starter application for [Laravel for Rust](https://laravel.com/rust/docs) with authentication, account settings, and a small admin area already built. The frontend uses Inertia, React, TypeScript, Tailwind, and [shadcn/ui](https://ui.shadcn.com).

> Laravel for Rust is in beta. Releases before 1.0 may change APIs, so this project may need updates when you upgrade `laravel-rust`.

## Features

- Log in, register, log out, and "remember me", with throttled login attempts
- Password reset and email verification
- Settings for profile, password, signing out other sessions, deleting the account, and light or dark appearance
- A sidebar layout with breadcrumbs, toasts, and a persisted collapsed state
- Admin area for administrators: user statistics and user management with search, role filter, sorting, and pagination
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
| `src/http/handlers/auth/` | Login, registration, password reset, and email verification |
| `src/http/handlers/settings/` | Profile, password, and other-session handlers |
| `src/http/handlers/admin/` | Admin overview and user management |
| `src/models/user.rs` | `User`, `Role`, `UserPolicy`, and `UserFactory` |
| `src/console/promote_user.rs` | The `user:promote` command |
| `resources/js/pages/` | Inertia pages, grouped as `auth/`, `settings/`, and `admin/` |
| `resources/js/layouts/` | App, auth, and settings layouts. `resources/js/app.tsx` picks one by page name |
| `resources/js/components/ui/` | shadcn/ui components. Add more with `npx shadcn@latest add <component>` |
| `tests/` | Feature tests |

## License

Released under the [MIT license](LICENSE.md).
