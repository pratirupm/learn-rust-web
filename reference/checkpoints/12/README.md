# todo-web

A server-rendered todo app in Rust, built one test at a time.

Stack: axum 0.8, Askama 0.16 (compile-time templates), SQLx 0.9 + SQLite, tokio, Pico CSS.
No JavaScript, no HTMX, no custom stylesheet.

## Run

```bash
cargo run
# http://127.0.0.1:3000
```

Configuration:

```bash
PORT=4000 DATABASE_PATH=/tmp/todos.db cargo run
```

## Test

```bash
cargo test                     # unit + HTTP end-to-end tests
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

The E2E suite starts the real server on an ephemeral port against a temporary
SQLite file and drives it over HTTP, including 303 redirects, validation, XSS
escaping, restart persistence, and 20 concurrent writes.

## Routes

| Route | Method | Behavior |
|---|---|---|
| `/` | GET | List, filter via `?filter=all\|active\|done`, add form |
| `/todos` | POST | Validate + insert, 303 redirect |
| `/todos/{id}/toggle` | POST | Flip done |
| `/todos/{id}/delete` | POST | Delete |
| `/todos/{id}/edit` | GET | Edit form |
| `/todos/{id}` | POST | Update title |
| `/health` | GET | `ok` |
