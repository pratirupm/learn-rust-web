---
title: A server that answers
description: Add axum, a health route, and a test that drives the router without a socket.
---

If HTTP, requests, or status codes are new, read [the web primer](/learn-rust-web/start/web-primer/) first. The store works, but nothing can talk to it yet. A web server listens for
requests, reads them, and writes responses. In Rust, axum gives us a router and
a small vocabulary for those two sides.

We start with one route: `/health`. It answers `ok`. That sounds too small to
matter, but it is the first contract between the app and the outside world. Load
balancers, containers, and your own tests all ask the same question: is this
process alive?

The test for it does not open a port. It sends a request straight into the
router. That keeps the test fast and removes a whole class of failures: busy
ports, firewalls, and machines where `127.0.0.1` means something unusual.

## New words

| Word | Meaning |
|---|---|
| HTTP | the request/response protocol a browser uses |
| request | a method, path, headers, and optional body |
| response | a status, headers, and body |
| method | what a request wants, such as `GET` or `POST` |
| status code | a three-digit result such as `200` or `404` |
| header | named metadata on a request or response |
| router | the map from path and method to handler |
| handler | an async function that answers a request |
| state | data shared by handlers |
| extractor | a handler argument built from the request |
| socket | an operating-system endpoint for network traffic |

## Add the dependencies

```console
$ cargo add axum
$ cargo add tower-http --features trace
$ cargo add tracing tracing-subscriber
$ cargo add thiserror
$ cargo add --dev tower --features util
$ cargo add --dev http-body-util
```

axum brings `Router`, extractors, and responses. `tower` is the layer library
under axum; its `oneshot` helper sends one request through a service. `tracing`
writes structured log lines, and `tower-http` adds a request log layer.
`http-body-util` lets a test read a response body.

## The behavior

`GET /health` returns `200 OK` with the body `ok`.

Write the test in `tests/router.rs`:

<!-- verify: tests/router.rs -->
```rust title="tests/router.rs"
#[tokio::test]
async fn health_returns_ok() {
    let (_dir, app) = test_app().await;

    let response = app
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_text(response).await, "ok");
}
```

`oneshot` consumes the router for one request and returns a future. The test
awaits it, checks the status, then drains the body into text.

The helper is above the test:

<!-- verify: tests/router.rs -->
```rust title="tests/router.rs"
async fn test_app() -> (tempfile::TempDir, Router) {
    let dir = tempfile::tempdir().unwrap();
    let pool = todo_web::db::init(&dir.path().join("todos.db"))
        .await
        .unwrap();
    (dir, todo_web::app(pool))
}
```

It keeps the temporary directory alive for the test and builds the app from a
real database. `todo_web::app` does not exist yet, so the test fails to compile.
That is the next step.

The test file also needs its imports and a body helper:

<!-- verify: tests/router.rs -->
```rust title="tests/router.rs"
use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::response::Response;
use http_body_util::BodyExt;
use tower::ServiceExt;
```

<!-- verify: tests/router.rs -->
```rust title="tests/router.rs"
async fn body_text(response: Response) -> String {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    String::from_utf8(bytes.to_vec()).unwrap()
}
```

`BodyExt::collect` drains the response, and `from_utf8` turns the bytes into a
string so the test can look for words.

## The router

Create `src/web.rs` with its imports, state, and health handler:

```rust title="src/web.rs"
use axum::Router;
use axum::routing::get;
use sqlx::SqlitePool;
```

<!-- verify: src/web.rs -->
```rust title="src/web.rs"
#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
}
```

The state is a `SqlitePool`, which is already a small handle: cloning it shares
the connections instead of copying the database. Handlers receive a clone of the
state from axum.

<!-- verify: src/web.rs -->
```rust title="src/web.rs"
async fn health() -> &'static str {
    "ok"
}
```

A handler is an async function that returns something axum can turn into a
response. `&'static str` becomes a `200` with a text body. The static lifetime
means the text is stored in the program, not borrowed from a temporary.

For now the router has one route:

```rust
pub fn router(pool: SqlitePool) -> Router {
    Router::new()
        .route("/health", get(health))
        .with_state(AppState { pool })
}
```

`Router::new()` starts empty. `.route` maps a path and a method to a handler.
`with_state` hands every handler an `AppState`; a handler asks for it with a
`State<AppState>` argument. Later routes join this list.

Expose the router from the library. In `src/lib.rs`, add:

<!-- verify: src/lib.rs -->
```rust title="src/lib.rs"
pub mod web;
```

<!-- verify: src/lib.rs -->
```rust title="src/lib.rs"
pub use web::router as app;
```

`pub use` re-exports the function under a shorter name. Tests call
`todo_web::app(pool)`, and `main` will do the same.

## Start the process

`src/main.rs` turns the router into a running server. Start with its imports:

<!-- verify: src/main.rs -->
```rust title="src/main.rs"
use std::path::Path;

use tower_http::trace::TraceLayer;
```

The two imports bring the database path type and the request-log layer into
scope. Then the process entry point:

<!-- verify: src/main.rs -->
```rust title="src/main.rs"
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    let port = std::env::var("PORT")
        .ok()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(3000);
    let database_path = std::env::var("DATABASE_PATH").unwrap_or_else(|_| "todos.db".to_string());

    let pool = todo_web::db::init(Path::new(&database_path)).await?;
    let app = todo_web::app(pool).layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    tracing::info!("listening on http://{}", listener.local_addr()?);

    let shutdown = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown)
        .await?;

    Ok(())
}
```

`#[tokio::main]` starts the async runtime and runs the `async fn main` inside
it. `tracing_subscriber::fmt().init()` installs a logger. `PORT` and
`DATABASE_PATH` let the tests and you choose where the app listens and stores
data without editing code.

`TcpListener::bind` opens the socket. Port `0` would pick a free port; the
end-to-end tests use that trick later. `axum::serve` runs until the process
stops. The `shutdown` future resolves on Ctrl+C, and axum stops accepting new
connections before it returns.

Run the router test:

```console
$ cargo test --test router health_returns_ok
running 1 test
test health_returns_ok ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; ... filtered out; finished in 0.00s
```

Now run the app:

```console
$ cargo run
   Compiling todo-web v0.1.0 (...)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in ...
     Running `target/debug/todo-web`
2026-11-29T19:46:31.188874Z  INFO todo_web: listening on http://127.0.0.1:3000
```

In another terminal:

```console
$ curl http://127.0.0.1:3000/health
ok
```

The server is alive. Stop it with `Ctrl+C`.

## If something went wrong

**`cannot find function 'app' in crate 'todo_web'`**: the `pub use` line is
missing from `src/lib.rs`, or `src/web.rs` is not declared with `pub mod web;`.

**`Address already in use`**: another process holds port 3000. Run with
`PORT=3001 cargo run`, or stop the old process.

**`GET /health` returns 404**: the route is missing, or the server is running an
old build. Stop it and run `cargo run` again.

**`oneshot` needs a `Service`**: import `tower::ServiceExt` in the test. The
trait brings the method into scope.

## Save this step

```console
$ git add Cargo.toml Cargo.lock src/main.rs src/lib.rs src/web.rs tests/router.rs
$ git commit -m "Add health route"
```

The working state is saved.

## Going deeper

<details>
<summary>Why test the router without a socket?</summary>

A socket test checks HTTP plus the network plus the operating system. A router
test checks your routes and handlers. When it fails, the cause is in your code,
not in a port. The end-to-end step later adds one socket test on purpose, when
the behavior under test is the whole process.

</details>

The server answers. Next, it needs a page to answer with.

Next: [HTML from Rust](/learn-rust-web/part-3/html-from-rust/).
