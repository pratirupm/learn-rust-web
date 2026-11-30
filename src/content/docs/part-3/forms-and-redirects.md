---
title: Forms and redirects
description: Accept a POST, validate the title, store it, and redirect with 303.
---

A form submission is a request with a body. The browser encodes the fields, and
the server reads them. In axum, the `Form` extractor turns that body into a
struct.

The interesting part is what happens after a successful write. If the server
renders the list directly, a refresh resubmits the form and creates a duplicate.
The fix is a redirect: after a successful POST, answer `303 See Other` with a
`Location` header, and let the browser GET the list. The pattern is called
POST/redirect/GET, or PRG.

## New words

| Word | Meaning |
|---|---|
| form | the browser control that sends named fields |
| `POST` | the method that sends a body |
| body | the form fields or other data in a request |
| `303` | see another URL; the browser follows with `GET` |
| `422` | the body parsed but a value broke a rule |
| query string | the `?filter=active` part of a URL |

## The behavior

`POST /todos` with a valid title stores it, redirects to `/`, and the next GET
shows the task. Bad input re-renders the form with `422` and keeps the draft.

Add both tests to `tests/router.rs`:

<!-- verify: tests/router.rs -->
```rust title="tests/router.rs"
#[tokio::test]
async fn create_redirects_and_lists_task() {
    let (_dir, app) = test_app().await;

    let response = app
        .clone()
        .oneshot(
            Request::post("/todos")
                .header("content-type", "application/x-www-form-urlencoded")
                .body(Body::from("title=learn+rust"))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(response.headers().get("location").unwrap(), "/");

    let response = app
        .oneshot(Request::get("/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert!(body_text(response).await.contains("learn rust"));
}
```

<!-- verify: tests/router.rs -->
```rust title="tests/router.rs"
#[tokio::test]
async fn invalid_title_re_renders_with_422() {
    let (_dir, app) = test_app().await;

    let response = app
        .oneshot(
            Request::post("/todos")
                .header("content-type", "application/x-www-form-urlencoded")
                .body(Body::from("title=+++"))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body_text(response).await.contains("Task cannot be empty."));
}
```

`title=+++` is form encoding for three spaces. The handler trims them, sees an
empty title, and re-renders.

## Read the form

Add the form type beside the page struct:

<!-- verify: src/web.rs -->
```rust title="src/web.rs"
#[derive(Debug, Deserialize)]
struct TodoForm {
    title: String,
}
```

`Deserialize` lets axum build the struct from form fields. The field name matches
the input's `name="title"`. A missing field is a rejection: axum answers `422`
before the handler runs.

The handler is:

<!-- verify: src/web.rs -->
```rust title="src/web.rs"
async fn create(
    State(state): State<AppState>,
    Form(form): Form<TodoForm>,
) -> Result<Response, AppError> {
    match domain::validate_title(&form.title) {
        Ok(title) => {
            db::create(&state.pool, &title).await?;
            Ok(Redirect::to("/").into_response())
        }
        Err(message) => {
            let page = index_page(&state.pool, Filter::All, message, form.title).await?;
            Ok((StatusCode::UNPROCESSABLE_ENTITY, html(&page)?).into_response())
        }
    }
}
```

Replace the import block with the complete set:

<!-- verify: src/web.rs -->
```rust title="src/web.rs"
use askama::Template;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Form, Router};
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::db;
use crate::domain::{self, Counts, Filter, Todo};
use crate::error::{AppError, html};
```

`Form` reads the body, `Redirect` builds the success response, and the domain
types feed the page. `Form` must be the last argument: it reads the request
body, and the body can only be read once. `State` and other extractors that do
not consume the body can come before it.

`Redirect::to("/")` produces `303 See Other` and a `Location: /` header. The
browser follows it with a GET. The status is deliberate: `307` would repeat the
POST, and `301`/`302` are cached by some clients in surprising ways.

## The page helper

Both the index and the failed create need the same list and counts. Pull that
into `index_page`:

<!-- verify: src/web.rs -->
```rust title="src/web.rs"
async fn index_page(
    pool: &SqlitePool,
    filter: Filter,
    error: String,
    draft: String,
) -> Result<IndexPage, AppError> {
    let todos = db::all(pool).await?;
    let counts = domain::counts(&todos);
    let todos = domain::apply_filter(todos, filter);

    Ok(IndexPage {
        todos,
        filter: filter.as_str().to_string(),
        counts,
        error,
        draft,
    })
}
```

The page struct grows the fields the template needs:

<!-- verify: src/web.rs -->
```rust title="src/web.rs"
#[derive(Template)]
#[template(path = "index.html")]
struct IndexPage {
    todos: Vec<Todo>,
    filter: String,
    counts: Counts,
    error: String,
    draft: String,
}
```

`error` is an empty string when there is no error; the template checks
`!error.is_empty()`. `draft` goes back into the input so the user does not lose
what they typed. The `filter` and `counts` fields are used by the links and the
summary.

The template grows with the struct. Add the error notice above the form, and
bind the draft into the input:

```html
{% if !error.is_empty() %}
<article>
  <p><strong>{{ error }}</strong></p>
</article>
{% endif %}

<form method="post" action="/todos">
  <div role="group">
    <input type="text" name="title" value="{{ draft }}" placeholder="What needs doing?" aria-label="New task" required maxlength="200" autofocus>
    <button type="submit">Add</button>
  </div>
</form>
```

The `value="{{ draft }}"` is what makes a failed submission keep the typed text.
The error paragraph is the message from `validate_title`; the status code is
`422`, so tools and tests can tell it apart from a successful page.

Update the handler to use the helper:

<!-- verify: src/web.rs -->
```rust title="src/web.rs"
async fn index(
    State(state): State<AppState>,
    Query(query): Query<IndexQuery>,
) -> Result<Response, AppError> {
    let filter = query.filter.unwrap_or_default();
    let page = index_page(&state.pool, filter, String::new(), String::new()).await?;
    Ok(html(&page)?.into_response())
}
```

`Query(query)` reads the `?filter=` part of the URL. `unwrap_or_default()` uses
`Filter::All` when the parameter is absent. The `IndexQuery` struct is small:

<!-- verify: src/web.rs -->
```rust title="src/web.rs"
#[derive(Debug, Deserialize)]
struct IndexQuery {
    filter: Option<Filter>,
}
```

An unknown filter value is a deserialization error, and axum answers `400`. The
end-to-end test checks that later.

## The error helper

The handler uses `AppError` and `html`. Give them a small working shape in
`src/error.rs`; the next step replaces this with named error variants:

```rust
use askama::Template;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};

pub struct AppError(anyhow::Error);

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        tracing::error!("{:#}", self.0);
        (StatusCode::INTERNAL_SERVER_ERROR, "internal server error").into_response()
    }
}

impl<E> From<E> for AppError
where
    E: Into<anyhow::Error>,
{
    fn from(error: E) -> Self {
        Self(error.into())
    }
}

pub fn html<T: Template>(template: &T) -> Result<Html<String>, AppError> {
    template.render().map(Html).map_err(|error| AppError(error.into()))
}
```

The blanket `From` impl is what lets `?` turn a SQLx or Askama error into
`AppError`. Every failure becomes a logged `500` for now; the next step gives
the important ones their own status. Register the module in `src/lib.rs`:

<!-- verify: src/lib.rs -->
```rust title="src/lib.rs"
pub mod error;
```

Run the two tests:

```console
$ cargo test --test router create_redirects_and_lists_task
running 1 test
test create_redirects_and_lists_task ... ok

$ cargo test --test router invalid_title_re_renders_with_422
running 1 test
test invalid_title_re_renders_with_422 ... ok
```

Open the app, type a task, and press Add. The browser lands back on `/` with the
task visible. Refresh the page: no duplicate appears. The redirect did its job.

## If something went wrong

**`422 Unprocessable Entity`**: the body decoded but a field is missing or
invalid. Check `name="title"`. A wrong or missing content type is `415`.

**`405 Method Not Allowed`**: the path exists with another method. If no route
exists at all, the answer is `404`.

**The task duplicates on refresh**: the handler is rendering the page instead of
redirecting. Return `Redirect::to("/")` on success.

**`missing field 'title'`**: the form input name and the struct field must match
exactly.

## Save this step

```console
$ git add src/web.rs src/error.rs src/lib.rs templates/index.html tests/router.rs
$ git commit -m "Create todos from a form"
```

The working state is saved.

## Going deeper

<details>
<summary>Why 303 instead of 302?</summary>

`303 See Other` says “the response is at another URL, fetch it with GET.” `302
Found` historically left the method ambiguous, and some clients repeated the
POST. For forms, `303` is the clear instruction.

</details>

Creating works. Next, failures get a type and a status code instead of a panic.

Next: [errors become responses](/learn-rust-web/part-3/errors-become-responses/).
