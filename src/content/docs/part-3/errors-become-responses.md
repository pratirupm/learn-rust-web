---
title: Errors become responses
description: Give failures a type, convert them to status codes, and cover the 404 and 405 cases.
---

A handler can fail because the database is unavailable, a template cannot
render, or the requested task does not exist. Each failure needs a status code
and a response body. If the handler panics, the connection drops and the browser
shows nothing useful.

We want one error type that every handler returns. Rust's `?` operator converts
the specific error into that type, and one `IntoResponse` implementation decides
what the client sees. The logs keep the details; the browser gets a short,
honest message.

## New words

| Word | Meaning |
|---|---|
| trait | a set of methods a type can implement |
| `IntoResponse` | the axum trait that turns a value into a response |
| fallback | the handler for an unknown path |
| `404` | not found |
| `405` | the path exists with another method |

## The behavior

An unknown path returns `404`, and the wrong method on a known path returns
`405`. Database and template failures return `500` without leaking internals.

The router tests already cover the first two:

<!-- verify: tests/router.rs -->
```rust title="tests/router.rs"
#[tokio::test]
async fn unknown_routes_are_404_and_wrong_methods_are_405() {
    let (_dir, app) = test_app().await;

    let response = app
        .clone()
        .oneshot(Request::get("/missing").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert!(body_text(response).await.contains("not found"));

    let response = app
        .oneshot(Request::get("/todos").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
}
```

Run it. The 405 assertion passes already because axum knows `/todos` only
accepts POST. The 404 status is already the default, but the body assertion fails
until our fallback is registered and returns `not found`.

## The error type

Replace the temporary `html` helper with `src/error.rs`:

<!-- verify: src/error.rs -->
```rust title="src/error.rs"
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    Db(#[from] sqlx::Error),
    #[error(transparent)]
    Template(#[from] askama::Error),
    #[error("not found")]
    NotFound,
}
```

`thiserror` generates the `Display` and `Error` implementations from the
attributes. `#[from]` also generates `From<sqlx::Error>` and
`From<askama::Error>`, which is what `?` calls. A database error becomes
`AppError::Db`; a template error becomes `AppError::Template`; a missing row
becomes `AppError::NotFound` when we choose it.

No variant carries a user-facing message. The details stay in the error value
and go to the log. The response gets a fixed message.

## The response

<!-- verify: src/error.rs -->
```rust title="src/error.rs"
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::Db(error) => {
                tracing::error!(%error, "database error");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal server error")
            }
            Self::Template(error) => {
                tracing::error!(%error, "template error");
                (StatusCode::INTERNAL_SERVER_ERROR, "internal server error")
            }
            Self::NotFound => (StatusCode::NOT_FOUND, "not found"),
        };

        (status, message).into_response()
    }
}
```

`IntoResponse` is the trait axum uses to turn a value into a `Response`. A
handler that returns `Result<T, AppError>` works when both `T` and `AppError`
implement it. The match chooses a status and a short body; the error details are
logged with `tracing::error!`.

Returning `"internal server error"` is not hiding a bug from you. The terminal
has the real message, and the client cannot use a database path or a SQL
fragment.

The rendering helper returns our error:

<!-- verify: src/error.rs -->
```rust title="src/error.rs"
pub fn html<T: Template>(template: &T) -> Result<Html<String>, AppError> {
    template.render().map(Html).map_err(AppError::Template)
}
```

Handlers call `html(&page)?`, and a broken template becomes a `500` through the
same `?` path as a database failure.

## The fallback

A `404` for an unknown path does not come from a route handler. Register a
fallback on the router:

<!-- verify: src/web.rs -->
```rust title="src/web.rs"
async fn not_found() -> impl IntoResponse {
    (StatusCode::NOT_FOUND, "not found")
}
```

The route list ends with the fallback.

```rust
        .fallback(not_found)
```

`fallback` runs when no route matches. It returns a tuple of status and body;
axum turns the tuple into a response. Put it on the router before
`.with_state`.

Add the imports at the top of `src/web.rs`:

```rust
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};
use crate::error::{AppError, html};
```

Run the router tests:

```console
$ cargo test --test router
running 5 tests
test health_returns_ok ... ok
test index_renders_empty_state ... ok
test create_redirects_and_lists_task ... ok
test invalid_title_re_renders_with_422 ... ok
test unknown_routes_are_404_and_wrong_methods_are_405 ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
```

The passing run is the evidence for this step.

## If something went wrong

**`the trait bound 'AppError: IntoResponse' is not satisfied`**: the impl block is
missing, or it is in a different module and not imported.

**`the trait 'From<sqlx::Error>' is not implemented for 'AppError'`**: the
`#[from]` attribute is missing on the variant.

**`404` still returns the default axum page**: `.fallback(not_found)` is
missing. The order relative to `.with_state` is a style choice in axum 0.8, not
the cause.

**`405` becomes `404`**: the path has no route at all, so axum cannot know the
method is wrong. Register the route first. A wrong content type is `415`, not
`422`.

## Save this step

```console
$ git add src/error.rs src/web.rs src/lib.rs tests/router.rs
$ git commit -m "Map application errors to responses"
```

The working state is saved.

## Going deeper

<details>
<summary>Why not put the user message in the error variant?</summary>

You can, and for validation errors we do: the handler re-renders the form with a
message meant for a person. For infrastructure failures, the message is not
useful to the client and may reveal paths or SQL. The split is: validation
errors are part of the form, server errors are part of the log.

</details>

Errors have a shape. Next, the list gets buttons.

Next: [read, toggle, delete](/learn-rust-web/part-4/read-toggle-delete/).
