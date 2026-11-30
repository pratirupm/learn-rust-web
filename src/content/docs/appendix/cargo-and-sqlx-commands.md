---
title: Cargo and SQLx commands
description: The commands used in the book, with the output they should produce.
---

Run these from the project folder, `todo-web/`, unless a line says otherwise.

## Cargo

| Command | What it does |
|---|---|
| `cargo new todo-web --vcs none` | Create a project without a nested Git repository |
| `cargo add axum` | Add a dependency |
| `cargo add --dev tempfile` | Add a test-only dependency |
| `cargo check` | Type-check without producing a binary |
| `cargo build` | Build the debug binary |
| `cargo build --release` | Build the optimized binary |
| `cargo run` | Build and run |
| `cargo test` | Build and run every test |
| `cargo test --test router` | Run one integration test file |
| `cargo test --test router health_returns_ok` | Run one test by name |
| `cargo fmt` | Format the code |
| `cargo fmt --check` | Fail if formatting differs |
| `cargo clippy --all-targets -- -D warnings` | Lint every target and fail on warnings |
| `cargo clean` | Delete build output |

The binary lands in `target/debug/todo-web` or `target/release/todo-web`. The
`target/` folder is build output; do not edit it and do not commit it.

## Environment

| Variable | Default | Meaning |
|---|---|---|
| `PORT` | `3000` | Port the server binds on `127.0.0.1` |
| `DATABASE_PATH` | `todos.db` | SQLite file path |
| `BASE_URL` | `http://127.0.0.1:3000` | Base URL for password-reset links |
| `SECURE_COOKIES` | `false` | Add `Secure` to session and CSRF cookies |
| `CSRF_SECRET` | random at startup | HMAC key for CSRF tokens; set a stable value in production |
| `RUST_LOG` | unset | The book uses `tracing_subscriber`'s default filter |

Example:

```console
$ PORT=4000 DATABASE_PATH=/tmp/todos.db cargo run
```

These variables are optional; the app has defaults for local work.

## SQLx

The book uses the runtime query functions, not the compile-time macros.

| Call | Purpose |
|---|---|
| `sqlx::query("...").execute(pool)` | Run a write; returns rows affected |
| `sqlx::query_as::<_, Todo>("...").fetch_all(pool)` | Read many rows into structs |
| `sqlx::query_as::<_, Todo>("...").fetch_optional(pool)` | Read zero or one row |
| `.bind(value)` | Send a value separately from the SQL |
| `result.rows_affected()` | Number of rows changed |

The two query shapes in the single-user app (Parts 2–5):

<!-- verify: src/db.rs -->
```rust title="src/db.rs"
    sqlx::query("INSERT INTO todos (title, done) VALUES (?, 0)")
        .bind(title)
        .execute(pool)
        .await?;
```

<!-- verify: src/db.rs -->
```rust title="src/db.rs"
    sqlx::query_as::<_, Todo>("SELECT id, title, done FROM todos WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
```

Every value is bound. A `format!` that puts a title into the SQL string is a bug,
not a shortcut.

## SQLite

The database file is created on first run. WAL mode leaves `todos.db-wal` and
`todos.db-shm` beside it while the app runs; that is normal. Copy the `.db` file
when the app is stopped for a simple backup.
