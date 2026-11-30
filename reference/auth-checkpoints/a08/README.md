# todo-web-auth

The authenticated version of `reference/todo-web`: accounts, per-user tasks,
sessions, CSRF protection, and password reset. It is still a server-rendered,
no-JavaScript app built with axum, Askama, SQLx + SQLite, and Pico CSS.

## Run

```bash
cargo run
# http://127.0.0.1:3000
```

Configuration:

```bash
PORT=4000 \
DATABASE_PATH=/tmp/todos.db \
BASE_URL=http://127.0.0.1:4000 \
SECURE_COOKIES=false \
cargo run
```

`BASE_URL` is used to build password-reset links. Set `SECURE_COOKIES=true`
behind HTTPS; it adds `Secure` to cookies and enables HSTS.

In development `ConsoleMailer` prints reset links with `tracing::info!`.
Production would provide another `Mailer` implementation.

## Test

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The integration suite starts the real server on an ephemeral port against a
temporary SQLite database. It uses a recording mailer to read reset links.

## Routes

| Route | Method | Access | Behavior |
|---|---|---|---|
| `/` | GET | signed in | List, filter via `?filter=all\|active\|done`, add form |
| `/todos` | POST | signed in | Validate + insert, 303 redirect |
| `/todos/{id}/toggle` | POST | signed in | Flip done |
| `/todos/{id}/delete` | POST | signed in | Delete |
| `/todos/{id}/edit` | GET | signed in | Edit form |
| `/todos/{id}` | POST | signed in | Update title |
| `/signup` | GET / POST | public | Create account and session |
| `/login` | GET / POST | public | Verify password, rotate session |
| `/logout` | POST | CSRF | Delete session and clear cookie |
| `/forgot-password` | GET / POST | public | Generate and email a reset link |
| `/reset-password/{token}` | GET / POST | public | Choose a new password |
| `/health` | GET | public | `ok` |
| `/static/*` | GET | public | Pico CSS |

Every POST expects a `csrf` form field that matches the `csrf` cookie.
Password-reset responses are `Cache-Control: no-store`.

## Security model

- Passwords use Argon2id; 12 to 128 characters.
- Session and reset tokens are 32 random bytes, base64url encoded. Only their
  SHA-256 hashes are stored.
- Session cookies are `HttpOnly`, `SameSite=Lax`, `Path=/`, and last 7 days.
- CSRF uses a double-submit cookie and constant-time comparison.
- Login failures and reset requests are limited to 5 per 15 minutes per email.
- Security headers include CSP, nosniff, referrer policy, frame denial,
  permissions policy, and HSTS in production.
- Pico CSS v2.1.1 (MIT) is served locally from `static/pico.min.css`.
