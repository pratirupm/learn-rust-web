---
title: Filters and editing
description: Parse a query string, narrow the list, and give every task an edit form.
---

A long list needs a way to narrow. A wrong title needs a way to fix. Both are
small additions to the shape we already have: a GET that reads data, and a POST
that changes one row.

The filter arrives in the query string, after the `?`. The edit form arrives at
its own URL and posts back to the task's URL. In both cases the handler validates
input and either redirects or re-renders with a message.

## New words

| Word | Meaning |
|---|---|
| query string | the part of a URL after `?` |
| `serde` | the library that turns text into structs |
| `Option<T>` | `Some(value)` or `None` |
| validation | checking a value against a rule |
| edit form | a form prefilled with the current value |

## The behavior

`?filter=active` shows only open tasks, `?filter=done` shows only completed
ones, and `?filter=all` shows everything. An unknown value is a `400`. A task's
edit form is prefilled, saving it redirects, and a missing id is `404`.

The router test covers the whole path:

<!-- verify: tests/router.rs -->
```rust title="tests/router.rs"
#[tokio::test]
async fn filters_and_edit_work() {
    let (_dir, app) = test_app().await;
    post_title(&app, "alpha-task").await;
    post_title(&app, "beta-task").await;
    app.clone()
        .oneshot(
            Request::post("/todos/1/toggle")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    let active = get_text(&app, "/?filter=active").await;
    assert!(active.contains("beta-task"));
    assert!(!active.contains("alpha-task"));

    let done = get_text(&app, "/?filter=done").await;
    assert!(done.contains("alpha-task"));
    assert!(!done.contains("beta-task"));

    let invalid = app
        .clone()
        .oneshot(Request::get("/?filter=lol").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(invalid.status(), StatusCode::BAD_REQUEST);

    let page = get_text(&app, "/todos/1/edit").await;
    assert!(page.contains("value=\"alpha-task\""));

    let response = app
        .clone()
        .oneshot(
            Request::post("/todos/1")
                .header("content-type", "application/x-www-form-urlencoded")
                .body(Body::from("title=new+title"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert!(get_text(&app, "/").await.contains("new title"));

    let missing = app
        .oneshot(Request::get("/todos/999/edit").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(missing.status(), StatusCode::NOT_FOUND);
}
```

The filter values are `deserialize`d into the enum from the type step. An
unknown string fails deserialization, and axum's `Query` extractor answers
`400` before the handler runs. That is why the test expects `400`, not a
fallback to `all`.

## The edit page

Add `templates/edit.html`:

<!-- verify: templates/edit.html -->
```html title="templates/edit.html"
{% extends "base.html" %}

{% block title %}Edit task{% endblock %}

{% block content %}
<h1>Edit task</h1>

{% if !error.is_empty() %}
<article>
  <p><strong>{{ error }}</strong></p>
</article>
{% endif %}

<form method="post" action="/todos/{{ todo.id }}">
  <label for="title">Task</label>
  <input type="text" id="title" name="title" value="{{ draft }}" required maxlength="200" autofocus>
  <div role="group">
    <button type="submit">Save</button>
    <a href="/" role="button" class="secondary outline">Cancel</a>
  </div>
</form>
{% endblock %}
```

The form posts to `/todos/{id}`. The `value` is the draft, so a validation error
keeps the text the user typed. The label is tied to the input by `for` and `id`.

The page struct is:

<!-- verify: src/web.rs -->
```rust title="src/web.rs"
#[derive(Template)]
#[template(path = "edit.html")]
struct EditPage {
    todo: Todo,
    error: String,
    draft: String,
}
```

`todo` provides the id for the action. `draft` provides the text. Keeping them
separate means a failed save can show the typed draft even though the stored
title is still the old one.

The GET handler:

<!-- verify: src/web.rs -->
```rust title="src/web.rs"
async fn edit_form(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    let todo = db::get(&state.pool, id).await?.ok_or(AppError::NotFound)?;
    let draft = todo.title.clone();
    let page = EditPage {
        todo,
        error: String::new(),
        draft,
    };
    Ok(html(&page)?.into_response())
}
```

`db::get` returns `Option<Todo>`. `ok_or(AppError::NotFound)?` turns `None` into
the 404 path. The clone is deliberate: `todo` is moved into the page, and the
draft needs the same text before the move.

## Saving an edit

<!-- verify: src/web.rs -->
```rust title="src/web.rs"
async fn update(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Form(form): Form<TodoForm>,
) -> Result<Response, AppError> {
    match domain::validate_title(&form.title) {
        Ok(title) => {
            if db::update_title(&state.pool, id, &title).await? {
                Ok(Redirect::to("/").into_response())
            } else {
                Err(AppError::NotFound)
            }
        }
        Err(message) => {
            let todo = db::get(&state.pool, id).await?.ok_or(AppError::NotFound)?;
            let page = EditPage {
                todo,
                error: message,
                draft: form.title,
            };
            Ok((StatusCode::UNPROCESSABLE_ENTITY, html(&page)?).into_response())
        }
    }
}
```

The success path updates one row and redirects. The validation path re-renders
the edit page with `422`, the message, and the draft. The missing row is checked
in both paths, so a stale link cannot create a new task by accident.

With the handlers in place, add their routes. The router is now complete:

<!-- verify: src/web.rs -->
```rust title="src/web.rs"
pub fn router(pool: SqlitePool) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/todos", post(create))
        .route("/todos/{id}/toggle", post(toggle))
        .route("/todos/{id}/delete", post(delete))
        .route("/todos/{id}/edit", get(edit_form))
        .route("/todos/{id}", post(update))
        .route("/health", get(health))
        .fallback(not_found)
        .with_state(AppState { pool })
}
```

The edit form and the update route use different methods: GET
`/todos/{id}/edit` shows the form; POST `/todos/{id}` saves it.

## The filter links

The template shows the three filters as plain links. They put the filter in the
URL; the toggle and delete forms still return to `/`.

```html
  <ul>
    <li><a href="/?filter=all"{% if filter == "all" %} aria-current="page"{% endif %}>All ({{ counts.total }})</a></li>
    <li><a href="/?filter=active"{% if filter == "active" %} aria-current="page"{% endif %}>Active ({{ counts.active }})</a></li>
    <li><a href="/?filter=done"{% if filter == "done" %} aria-current="page"{% endif %}>Done ({{ counts.done }})</a></li>
  </ul>
```

`filter` is a `String` in the page struct, so Askama can compare it to a literal.
`aria-current="page"` tells a screen reader which view is active; the CSS also
styles it.

The toggle and delete forms do not preserve the filter. That is a known
trade-off in this version: after a mutation the browser returns to `/`. A later
exercise adds a hidden `next` field.

## Run the tests

```console
$ cargo test --test router
running 7 tests
test health_returns_ok ... ok
test unknown_routes_are_404_and_wrong_methods_are_405 ... ok
test index_renders_empty_state ... ok
test create_redirects_and_lists_task ... ok
test invalid_title_re_renders_with_422 ... ok
test toggle_and_delete_change_the_list ... ok
test filters_and_edit_work ... ok

test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
```

Open the app, add a task, edit it, and try the three filters. The URLs change;
the page does not reload from a client-side router, because there is no client
router. The server renders each view.

## If something went wrong

**`400 Bad Request` on `?filter=lol`**: that is the expected behavior. The
`Filter` enum only accepts `all`, `active`, and `done`.

**`404` on the edit page**: the row is missing. A non-integer id in the URL is
a `400` from the `Path<i64>` extractor.

**The edit form is empty**: the `draft` field is not passed, or the template uses
`todo.title` instead. Use `draft` so a failed save keeps the typed text.

**The save works but the list does not change**: the SQL updates the wrong id, or
the redirect goes to a cached page. Check `update_title` and run the test.

## Save this step

```console
$ git add src/web.rs templates/edit.html templates/index.html tests/router.rs
$ git commit -m "Filter and edit todos"
```

The working state is saved.

## Going deeper

<details>
<summary>Why is an invalid filter a 400 and not “show all”?</summary>

Silently falling back hides a broken link or a typo. A `400` tells the caller the
request is malformed. The app's own links always send valid values, so a person
never sees this page unless they edit the URL by hand.

</details>

Every route works from inside the process. Next, we prove it from outside.

Next: [from the outside](/learn-rust-web/part-4/from-the-outside/).
