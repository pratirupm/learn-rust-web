---
title: The finished app
description: The file map, routes, tests, and known limits of the final authenticated app.
---

The final app lives in `reference/todo-web-auth/` beside this site. The
single-user version from Parts 2–5 remains in `reference/todo-web/` as the
single-user state. Neither is part of the published site; both are sources the
code quotes are checked against.

## Files

```text
todo-web-auth/
├── Cargo.toml
├── src/
│   ├── main.rs        process startup
│   ├── lib.rs         module list and app exports
│   ├── domain.rs      Todo, Filter, counts, title rules
│   ├── db.rs          schema, users, sessions, reset, todos
│   ├── auth.rs        passwords, tokens, cookies, CSRF, CurrentUser
│   ├── error.rs       AppError and IntoResponse
│   ├── mailer.rs      Mailer trait and ConsoleMailer
│   ├── rate_limit.rs  login/reset limiter
│   └── web.rs         routes, handlers, page structs, headers
├── templates/
│   ├── base.html
│   ├── index.html
│   ├── edit.html
│   ├── signup.html
│   ├── login.html
│   ├── forgot.html
│   ├── reset.html
│   └── message.html
├── static/
│   └── pico.min.css   self-hosted for the CSP
└── tests/
    └── auth.rs        auth, CSRF, IDOR, reset, headers
```

## Routes

| Method | Path | Access |
|---|---|---|
| GET | `/signup` | public |
| POST | `/signup` | public, CSRF |
| GET | `/login` | public |
| POST | `/login` | public, CSRF, rate limited |
| POST | `/logout` | signed in, CSRF |
| GET | `/forgot-password` | public |
| POST | `/forgot-password` | public, CSRF, rate limited |
| GET | `/reset-password/{token}` | public, single-use token |
| POST | `/reset-password/{token}` | public, single-use token, CSRF |
| GET | `/` | signed in |
| POST | `/todos` | signed in, CSRF |
| POST | `/todos/{id}/toggle` | signed in, owner, CSRF |
| POST | `/todos/{id}/delete` | signed in, owner, CSRF |
| GET | `/todos/{id}/edit` | signed in, owner |
| POST | `/todos/{id}` | signed in, owner, CSRF |
| GET | `/health` | public |
| GET | `/static/*` | public |

## Tests

| Suite | Tests | What it covers |
|---|---:|---|
| unit (`lib`) | 12 | title rules, filters, counts, auth/token/CSRF helpers, rate limiter |
| integration (`tests/auth.rs`) | 25 | signup, login, logout, CSRF, rate limit, reset, IDOR, headers, escaping |

The auth suite is the security test matrix. It uses two cookie jars for the IDOR
cases and a recording mailer for the reset link.

## Known limits

- The reset link is printed to the console; there is no email delivery.
- No email verification, password reset hardening beyond the token, or 2FA.
- No OAuth, SSO, roles, or sharing.
- Rate limiting is per process and in memory.
- SQLite only; no Postgres adapter.
- The app is not deployed; the book site is.

These are deliberate scope decisions, not hidden gaps. The security review
chapter lists them and the next steps.
