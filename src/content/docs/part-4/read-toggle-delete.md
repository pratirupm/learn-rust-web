---
title: Read, toggle, delete
description: Wire the list to SQLite, then add the toggle and delete buttons with real status codes.
---

The create form works, but the list still shows an empty state and the other
buttons have nowhere to go. This step connects the page to the store and adds
the two mutations a todo list needs every day: tick a task done, and remove it.

Both mutations are forms. The browser sends a POST with no body, the server
changes one row, and the response is another redirect. The id in the URL decides
which row. If the row is gone, the answer is `404`, not a silent success.

## The behavior

The list shows stored tasks. Toggling flips done and the page shows a struck
title. Deleting removes the row. A missing id returns `404`.

The test needs two helpers. The first creates a task through the form route:

<!-- verify: tests/router.rs -->
```rust title="tests/router.rs"
async fn post_title(app: &Router, title: &str) -> Response {
    app.clone()
        .oneshot(
            Request::post("/todos")
                .header("content-type", "application/x-www-form-urlencoded")
                .body(Body::from(format!("title={}", urlencode(title))))
                .unwrap(),
        )
        .await
        .unwrap()
}
```

The second reads a page as text:

<!-- verify: tests/router.rs -->
```rust title="tests/router.rs"
async fn get_text(app: &Router, path: &str) -> String {
    let response = app
        .clone()
        .oneshot(Request::get(path).body(Body::empty()).unwrap())
        .await
        .unwrap();
    body_text(response).await
}
```

A tiny encoder keeps spaces valid in a form body:

<!-- verify: tests/router.rs -->
```rust title="tests/router.rs"
fn urlencode(value: &str) -> String {
    value.replace(' ', "+")
}
```

`+` is form encoding for a space. The helper is deliberately small; a general
encoder belongs in a crate, and `reqwest` uses one in the outside tests.

Now the test:

Write the router test in `tests/router.rs`:

<!-- verify: tests/router.rs -->
```rust title="tests/router.rs"
#[tokio::test]
async fn toggle_and_delete_change_the_list() {
    let (_dir, app) = test_app().await;
    post_title(&app, "toggle me").await;

    let response = app
        .clone()
        .oneshot(
            Request::post("/todos/1/toggle")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert!(
        get_text(&app, "/")
            .await
            .contains("<del>toggle me</del>")
    );

    let response = app
        .clone()
        .oneshot(
            Request::post("/todos/1/delete")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert!(!get_text(&app, "/").await.contains("toggle me"));

    let response = app
        .oneshot(
            Request::post("/todos/999/delete")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
```

The test uses id `1` because each test owns a fresh database. It checks the
redirect status, the struck title, the removal, and the missing-id response.

## The list handler

The index handler already calls `index_page`. That helper now owns the query and
the counts:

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

`index_page` turns the rows into the view the template expects:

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

`db::all` returns `sqlx::Result<Vec<Todo>>`; `?` converts the error into
`AppError` through the `#[from]` attribute from the previous step. The counts are
computed before the filter so the links can show totals for each view.

The page struct is now complete:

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

The page struct now carries everything the template reads.

## Toggle

The handler is small because the database does the flip:

<!-- verify: src/web.rs -->
```rust title="src/web.rs"
async fn toggle(State(state): State<AppState>, Path(id): Path<i64>) -> Result<Response, AppError> {
    if db::toggle(&state.pool, id).await? {
        Ok(Redirect::to("/").into_response())
    } else {
        Err(AppError::NotFound)
    }
}
```

`Path(id)` extracts the number from `/todos/{id}/toggle`. `db::toggle` returns
`true` when one row changed. `false` means the id did not exist, so the handler
returns our `404`. This is the difference between “the request was understood”
and “the thing you asked about is not there.”

## Delete

Delete follows the same shape:

<!-- verify: src/web.rs -->
```rust title="src/web.rs"
async fn delete(State(state): State<AppState>, Path(id): Path<i64>) -> Result<Response, AppError> {
    if db::delete(&state.pool, id).await? {
        Ok(Redirect::to("/").into_response())
    } else {
        Err(AppError::NotFound)
    }
}
```

The SQL behind it checks `rows_affected() == 1`. A second delete of the same id
returns `false`, and the handler answers `404`. That is a deliberate choice: a
missing resource is not a successful delete.

## The completed router

The router now has the read, create, toggle, and delete routes:

```rust
pub fn router(pool: SqlitePool) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/todos", post(create))
        .route("/todos/{id}/toggle", post(toggle))
        .route("/todos/{id}/delete", post(delete))
        .route("/health", get(health))
        .fallback(not_found)
        .with_state(AppState { pool })
}
```

The edit and update routes arrive with their handlers in the next step, so every
step still compiles.

## The template rows

Each row has a toggle form and an actions form. The actions form uses two submit
buttons: one overrides the method to GET for the edit page, the other submits
the POST to delete. That keeps edit a link-like action without inventing a
second form:

```html
      <td>
        <form method="post" action="/todos/{{ todo.id }}/delete">
          <div role="group">
            <button type="submit" formmethod="get" formaction="/todos/{{ todo.id }}/edit" class="secondary outline">Edit</button>
            <button type="submit" class="secondary outline">Delete</button>
          </div>
        </form>
      </td>
```

`formmethod` and `formaction` are standard HTML attributes on a submit button.
The delete button uses the form's own method and action. No JavaScript runs.

Run the router tests:

```console
$ cargo test --test router
running 6 tests
test health_returns_ok ... ok
test unknown_routes_are_404_and_wrong_methods_are_405 ... ok
test index_renders_empty_state ... ok
test create_redirects_and_lists_task ... ok
test invalid_title_re_renders_with_422 ... ok
test toggle_and_delete_change_the_list ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.01s
```

The edit test passes because the edit code is already in the reference; if you
are building in order, expect that test to be red until the next step. The
important thing is that create, toggle, and delete are covered.

## If something went wrong

**`404` for a task that exists**: the id is a string in the form, and the path
extractor expects an integer. Check the URL and the `Path<i64>` type.

**The toggle button does nothing**: the `action` points at `/todos/{id}/toggle`,
but the router uses a different path. They must match exactly, including the
braces.

**Delete says `405`**: the form is a GET (a link) instead of a POST, or the
route is registered with `get`.

**The list is empty after a restart**: the app is using a different
`DATABASE_PATH`, or the row was never committed. The store step covers the file
location.

## Save this step

```console
$ git add src/web.rs templates/index.html tests/router.rs
$ git commit -m "Toggle and delete todos"
```

The working state is saved.

## Going deeper

<details>
<summary>Why send a POST for a delete?</summary>

HTML forms support GET and POST. A GET should be safe: following a link should
not change data. A delete changes data, so it is a POST. If JavaScript were
allowed, a `DELETE` method would be available; this app deliberately keeps the
baseline JavaScript-free, so POST is the honest choice.

</details>

The list is alive. Next, it learns to narrow itself and edit a title.

Next: [filters and editing](/learn-rust-web/part-4/filters-and-editing/).
