---
title: A store you can test
description: Add SQLite through SQLx, create the schema, and test create, list, and toggle.
---

The app needs to remember tasks after the process exits. SQLite is a small
database that lives in a single file. SQLx is a Rust library that sends SQL to
it and turns rows back into Rust values. Neither one needs a server to install
or a background service to keep running.

If SQL, tables, or rows are new, read [the web primer](/learn-rust-web/start/web-primer/) first. We add the store before the web layer on purpose. The database is testable on
its own, with a temporary file, no browser, and no port. When a test fails here,
the problem is in the query or the schema, not in HTTP.

## New words

| Word | Meaning |
|---|---|
| SQL | the language for a relational database |
| SQLite | a database stored in one file |
| table | a named set of rows with the same columns |
| row | one record in a table |
| query | a request to read or change data |
| bound parameter | a value sent separately from the SQL text |
| connection pool | a small set of reusable database connections |
| `.await` | pause this task until an async result is ready |

## The dependencies

The previous step added `sqlx`, `tokio`, `anyhow`, `serde`, and `tempfile` to
`Cargo.toml`. This chapter uses them. If you skipped that step, add them with
the commands in the model chapter before continuing.

## The behavior

A fresh database accepts a task, lists it back, and flips its done flag.

Write the tests first in a new file, `src/db.rs`:

<!-- verify: src/db.rs -->
```rust title="src/db.rs"
    async fn test_pool() -> (tempfile::TempDir, SqlitePool) {
        let dir = tempfile::tempdir().unwrap();
        let pool = init(&dir.path().join("todos.db"))
            .await
            .unwrap();
        (dir, pool)
    }

    #[tokio::test]
    async fn create_and_list() {
        let (_dir, pool) = test_pool().await;

        create(&pool, "first").await.unwrap();
        create(&pool, "second").await.unwrap();

        let todos = all(&pool).await.unwrap();
        assert_eq!(todos.len(), 2);
        assert_eq!(todos[0].title, "second");
        assert!(!todos[0].done);
    }
```

`#[tokio::test]` starts a small async runtime and runs the test function inside
it. `async fn test_pool` returns a temporary directory and a connection pool.
The directory is kept alive by the test, so the file is not deleted while SQLx
still has it open.

Add the toggle behavior:

<!-- verify: src/db.rs -->
```rust title="src/db.rs"
    #[tokio::test]
    async fn toggle_flips_done() {
        let (_dir, pool) = test_pool().await;
        create(&pool, "task").await.unwrap();

        let id = all(&pool).await.unwrap()[0].id;
        assert!(toggle(&pool, id).await.unwrap());
        assert!(all(&pool).await.unwrap()[0].done);
        assert!(toggle(&pool, id).await.unwrap());
        assert!(!all(&pool).await.unwrap()[0].done);
    }
```

Run `cargo test`. The compiler complains that `init`, `create`, `all`, `toggle`,
and `SqlitePool` do not exist. That is the next edit.

## Open the database

At the top of `src/db.rs`, import the tools:

<!-- verify: src/db.rs -->
```rust title="src/db.rs"
use std::path::Path;
use std::time::Duration;

use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};

use crate::domain::Todo;
```

The block groups standard library, external crates, and our own module, with a
blank line between groups. That is the house order, and it makes the file easier
to scan.

Now replace the missing `init` with the real one:

<!-- verify: src/db.rs -->
```rust title="src/db.rs"
pub async fn init(path: &Path) -> anyhow::Result<SqlitePool> {
    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(Duration::from_secs(5));

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS todos (
            id    INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            done  INTEGER NOT NULL DEFAULT 0
        )",
    )
    .execute(&pool)
    .await?;

    Ok(pool)
}
```

`create_if_missing(true)` lets the first run create the file. WAL journal mode
lets readers continue while a writer works. SQLite still serialises writers; the
busy timeout gives a writer five seconds to wait for the lock instead of failing
immediately. Five connections are enough
for one small app.

`CREATE TABLE IF NOT EXISTS` makes startup repeatable. The schema has an
autoincrement id, a required title, and an integer that stores `0` or `1` for
`done`.

The return type is `anyhow::Result<SqlitePool>`, not `sqlx::Result`. Startup can
fail for reasons beyond SQLx, such as a path that cannot be created. `anyhow`
gives every startup error one type and keeps `?` working across them.

## Create, list, and toggle

The queries are short. `create` binds the title instead of formatting it into
the SQL:

<!-- verify: src/db.rs -->
```rust title="src/db.rs"
pub async fn create(pool: &SqlitePool, title: &str) -> sqlx::Result<()> {
    sqlx::query("INSERT INTO todos (title, done) VALUES (?, 0)")
        .bind(title)
        .execute(pool)
        .await?;
    Ok(())
}
```

`?` is the placeholder SQLite uses. `.bind(title)` sends the text separately from
the SQL, so a title containing a quote cannot change the query. This is the rule
for every value in the book: bind, do not format.

`all` asks SQLx to build a `Vec<Todo>` from the rows:

<!-- verify: src/db.rs -->
```rust title="src/db.rs"
pub async fn all(pool: &SqlitePool) -> sqlx::Result<Vec<Todo>> {
    sqlx::query_as::<_, Todo>("SELECT id, title, done FROM todos ORDER BY id DESC")
        .fetch_all(pool)
        .await
}
```

`query_as::<_, Todo>` uses the `FromRow` derive from the previous step. The
column names match the struct fields: `id`, `title`, `done`. SQLite stores the
boolean as an integer, and SQLx converts it back.

`toggle` changes the flag in one statement:

<!-- verify: src/db.rs -->
```rust title="src/db.rs"
pub async fn toggle(pool: &SqlitePool, id: i64) -> sqlx::Result<bool> {
    let result = sqlx::query("UPDATE todos SET done = 1 - done WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() == 1)
}
```

`1 - done` flips zero to one and one to zero without reading the row first.
`rows_affected()` tells us whether the id existed. The handler will turn `false`
into a `404` later, instead of pretending the toggle worked.

Add the module to `src/lib.rs`:

<!-- verify: src/lib.rs -->
```rust title="src/lib.rs"
pub mod db;
```

Run the database tests:

```console
$ cargo test db::
running 2 tests
test db::tests::create_and_list ... ok
test db::tests::toggle_flips_done ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 5 filtered out; finished in 0.01s
```

The `survives_reopen` and `update_and_delete` tests are already in the reference
file; add them now if you want the full store before the server. They follow the
same shape as the two above.

## If something went wrong

**`(code: 14) unable to open database file`**: the directory in the path does not
exist. `tempfile` creates one for tests; the app's `todos.db` is resolved
against the directory you run it from.

**`no such table: todos`**: `init` was not called before the query. Every test
calls `test_pool()` first; the server will call `init` at startup.

**`database is locked`**: a writer waited longer than the busy timeout. Do not
open two pools on the same file in two tests; give each test its own temporary
directory.

**`the trait 'FromRow' is not implemented for 'Todo'`**: the derive is missing, or
the query's column names do not match the struct fields.

## Save this step

```console
$ git add Cargo.toml Cargo.lock src/lib.rs src/db.rs
$ git commit -m "Add SQLite store"
```

The working state is saved.

## Going deeper

<details>
<summary>Why not use the compile-time `query!` macro?</summary>

`sqlx::query!` checks SQL at compile time, which is excellent once a project is
stable. It needs a live database or a checked-in offline description at build
time. A reader following a book should not need a running database before the
first compile. The runtime `query` and `query_as` functions keep the first path
simple. The trade-off is that column mistakes surface at runtime, so the tests
earn their keep.

</details>

<details>
<summary>Why WAL?</summary>

Write-ahead logging lets one writer and several readers work at the same time.
Without it, a write can block every read until it finishes. The end-to-end test
sends twenty creates at once; WAL and the busy timeout are what keep that test
boring.

</details>

The store works. Next, the app gets a door for HTTP to knock on.

Next: [a server that answers](/learn-rust-web/part-3/a-server-that-answers/).
