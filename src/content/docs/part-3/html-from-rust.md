---
title: HTML from Rust
description: Render the empty todo page with an Askama template and test the response.
---

If HTML tags or attributes are new, the [web primer](/learn-rust-web/start/web-primer/) covers them. The server can say `ok`. A person needs a page. We could build HTML by joining
strings in Rust, but every title would need escaping by hand and every typo
would wait until runtime. A template engine keeps the HTML in a file and checks
the fields at compile time.

Askama compiles templates into Rust code. If a template asks for a field the
struct does not have, the build fails. If a title contains `<script>`, the
rendered page escapes it. That is the behavior we want before user text enters
the page.

## New words

| Word | Meaning |
|---|---|
| HTML | the language that describes a page |
| tag | the `<name>` marker around an element |
| element | a tag, its attributes, and its content |
| attribute | a named setting on a tag, such as `method` |
| template | a file with placeholders and tags |
| escaping | turning `<` into text so it cannot become a tag |

## Add the dependency

```console
$ cargo add askama
```

Askama 0.16 is the engine. There is no separate axum integration crate in this
book; a small helper renders the template into an axum response. That keeps the
error path in our code and avoids a dependency that changes with framework
versions.

## The behavior

`GET /` returns `200 OK` with a page that contains the add form and an empty
state.

Add the test to `tests/router.rs`:

<!-- verify: tests/router.rs -->
```rust title="tests/router.rs"
#[tokio::test]
async fn index_renders_empty_state() {
    let (_dir, app) = test_app().await;

    let response = app
        .oneshot(Request::get("/").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = body_text(response).await;
    assert!(body.contains("Nothing here yet."));
    assert!(body.contains("action=\"/todos\""));
}
```

The test looks for two things: the empty-state sentence and the form's action.
It does not compare the whole page, so a later style change will not break it.

Run `cargo test --test router index_renders_empty_state`. It fails because `/`
has no route.

## The layout

Create `templates/base.html`:

<!-- verify: templates/base.html -->
```html title="templates/base.html"
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{% block title %}Todo{% endblock %}</title>
  <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/@picocss/pico@2/css/pico.min.css">
</head>
<body>
  <main class="container">
    {% block content %}{% endblock %}
  </main>
</body>
</html>
```

`{% block title %}` and `{% block content %}` are extension points. A page
overrides them. The stylesheet is Pico. For now it loads from a CDN; the security part moves
it under `/static` so the CSP can forbid third-party assets. The app ships no
CSS of its own. `container` centers the content and adds a readable measure.

Now the page itself, `templates/index.html`:

```html
{% extends "base.html" %}

{% block title %}Todo{% endblock %}

{% block content %}
<h1>Today</h1>

<form method="post" action="/todos">
  <div role="group">
    <input type="text" name="title" placeholder="What needs doing?" aria-label="New task" required maxlength="200" autofocus>
    <button type="submit">Add</button>
  </div>
</form>

{% if todos.is_empty() %}
<p><em>Nothing here yet.</em></p>
{% else %}
<ul>
  {% for todo in todos %}
  <li>{{ todo.title }}</li>
  {% endfor %}
</ul>
{% endif %}
{% endblock %}
```

`{% extends %}` pulls in the layout. `{% if %}` and `{% for %}` are template
tags; `{{ todo.title }}` prints a value with HTML escaping. The form posts to
`/todos`, which we have not built yet, but the browser will not submit until a
person types something.

## The page struct

A template is backed by a Rust struct. Create one in `src/web.rs`:

```rust
#[derive(Template)]
#[template(path = "index.html")]
struct IndexPage {
    todos: Vec<Todo>,
}
```

`#[derive(Template)]` generates the rendering code. The `path` is relative to
`templates/`. The field `todos` is what `{% for todo in todos %}` walks.

The handler loads the list and renders:

```rust
async fn index(State(state): State<AppState>) -> Html<String> {
    let todos = db::all(&state.pool).await.unwrap();
    Html(IndexPage { todos }.render().unwrap())
}
```

This version uses `unwrap`, which is not the final shape; the next step replaces
it with a proper error response. It is here so the page can be seen before the
error machinery arrives.

Register the route in `router`:

```rust
        .route("/", get(index))
```

The order of `.route` calls does not matter. Add the imports axum and Askama
need at the top of `src/web.rs`:

```rust
use askama::Template;
use axum::extract::State;
use axum::response::Html;
use axum::routing::get;
use axum::Router;
use sqlx::SqlitePool;

use crate::db;
use crate::domain::Todo;
```

With the imports in place, the page can render.

## Run it

```console
$ cargo test --test router index_renders_empty_state
running 1 test
test index_renders_empty_state ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; ... filtered out; finished in 0.00s
```

Start the server and open <http://127.0.0.1:3000/>. You will see the heading, the
input, and “Nothing here yet.” The form does not work yet; there is no POST
route.

## If something went wrong

**`template 'index.html' not found`**: the file must be in `templates/` at the
project root, and the `path` is relative to that folder.

**`no field 'todos' on type 'IndexPage'`**: the template asks for a field the
struct does not have. Add it, or rename it on both sides.

**`the trait 'IntoResponse' is not implemented for 'Html<String>'`**: import
`axum::response::Html`, not another `Html` type.

**`cannot find attribute 'template'`**: the `askama::Template` derive is not in
scope, or the `askama` dependency is missing.

## Save this step

```console
$ git add Cargo.toml Cargo.lock src/web.rs templates/
$ git commit -m "Render the empty todo page"
```

The working state is saved.

## Going deeper

<details>
<summary>Why compile templates?</summary>

A template engine that reads files at runtime can fail when a field is missing
or a tag is malformed. Askama turns the template into Rust during the build, so
those mistakes become compiler errors. The cost is a rebuild when a template
changes; the benefit is that a page which builds is a page whose fields exist.

</details>

The page exists. Next, a form that changes something.

Next: [forms and redirects](/learn-rust-web/part-3/forms-and-redirects/).
