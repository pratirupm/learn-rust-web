---
title: Glossary
description: The Rust, web, and database words used in the book.
---

**async** — A function that can pause while waiting for I/O. Calling it returns
a future; nothing runs until the future is awaited or spawned.

**axum** — The HTTP framework used in the book. It maps a request to a handler
and turns the handler's return value into a response.

**borrow** — A reference to a value without taking ownership. `&T` reads; `&mut
T` writes. Many readers or one writer, never both.

**Askama** — A template engine that compiles HTML files into Rust. Templates
escape user text by default.

**connection pool** — A set of open database connections shared by handlers. The
pool is cheap to clone; the connections are reused.

**extractor** — A handler argument that axum builds from the request. `State`,
`Path`, `Query`, and `Form` are extractors.

**form** — The browser control that sends named fields in a request body. The app
uses `application/x-www-form-urlencoded`.

**future** — A value representing work that will finish later. A future does
nothing until it is awaited or spawned onto a runtime.

**handler** — An async function that receives extractors and returns something
axum can turn into a response.

**HTTP** — The request/response protocol a browser and a server speak.

**`IntoResponse`** — The axum trait that turns a value into an HTTP response.
Implement it once for `AppError` and every handler can return that error.

**migration** — A versioned change to a database schema. This app uses one
`CREATE TABLE IF NOT EXISTS` at startup; a larger app would add migrations.

**PRG** — POST/redirect/GET. A successful POST answers `303` and the browser
fetches the page with GET, so a refresh does not repeat the write.

**query string** — The part of a URL after `?`, such as `?filter=active`. serde
can deserialize it into a struct.

**`Result`** — Rust's success-or-failure type. `?` returns early on `Err` and
converts the error through `From`.

**runtime** — The executor that polls futures. tokio is the runtime here.

**SQLite** — A database stored in one file. It needs no server process.

**SQLx** — An async database library. The app uses runtime queries with bound
values.

**state** — Data shared by handlers. The app's state is the `SqlitePool`.

**status code** — The three-digit result in an HTTP response. See the status code
appendix.

**`String` and `&str`** — `String` owns text and can grow; `&str` borrows text
and cannot outlive its owner. Structs that store text use `String`.

**template** — An HTML file with placeholders and tags, rendered with data.

**tokio** — The async runtime and task API. `#[tokio::main]` starts it;
`tokio::spawn` adds a task.

**`Vec`** — A growable list. `Vec<Todo>` owns its todos.

**WAL** — SQLite's write-ahead log mode, which lets readers work while a writer
writes.
