---
title: Compiler errors
description: The messages this app produces, what they mean, and how to fix them.
---

Read the first line and the arrow first. The rest of the message often repeats
the same fact in more detail.

## `E0425: cannot find function`

```text
error[E0425]: cannot find function `validate_title` in this scope
```

The name is missing, misspelled, or inside another module. Check that the
function is at file scope and that the file is declared with `pub mod` in
`src/lib.rs`.

## `E0433: failed to resolve`

```text
error[E0433]: failed to resolve: use of undeclared crate or module `db`
```

The module is not declared, or the import path is wrong. Add `pub mod db;` to
`src/lib.rs`, and use `crate::db` from another module.

## `E0308: mismatched types`

```text
error[E0308]: mismatched types
expected `String`, found `&str`
```

A function promised an owned `String` and received a borrow, or the reverse. Use
`.to_string()` when the value must outlive the caller's text; use `&str` when the
function only reads.

## `the trait bound ... is not satisfied`

The full message names the missing trait and the type. Common causes:

- `Todo` lacks `#[derive(sqlx::FromRow)]` in a `query_as`.
- `AppError` lacks an `IntoResponse` implementation.
- A handler argument is not a valid extractor.

Read the `help:` line; it often names the missing import.

## `future is not Send`

The handler or task holds a value across an `.await` that cannot move between
threads. `Rc`, `RefCell`, and a `std::sync::MutexGuard` are the usual suspects.
Clone the data out, scope the guard, or use `tokio::sync::Mutex`.

## `the trait bound 'Form<TodoForm>: FromRequest' is not satisfied`

The `Form` extractor needs `serde::Deserialize` on the struct. It must also be
the last handler argument, because it consumes the request body.

## `no method named 'oneshot' found`

Import the trait that provides it:

```rust
use tower::ServiceExt;
```

Traits must be in scope for their methods to appear.

## `template 'index.html' not found`

Askama looks in `templates/` at the project root. The `path` in the attribute is
relative to that folder, not to `src/`.

## A test fails with `left` and `right`

This is not a compiler error. The program compiled and the test disagreed. The
left value is what the code produced; the right value is what the test expected.
Fix the code or the expectation, then run the test again.

## `database is locked`

Two writers are waiting on SQLite. Check that each test has its own temporary
directory, and that the pool uses WAL mode and a busy timeout. The reference
`init` sets both.
