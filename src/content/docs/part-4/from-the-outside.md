---
title: From the outside
description: Start a real server on a temporary port and drive the whole app over HTTP.
---

The router tests send requests without a socket. That is fast and focused, but
it skips the part a browser actually uses: a TCP connection, a port, a real
process, and a database file that survives a restart.

The end-to-end tests start the app the same way `main` does, on a free port, and
talk to it with an HTTP client. Each test gets its own temporary database. The
tests can run in parallel because no two share a file or a port.

## New words

| Word | Meaning |
|---|---|
| end-to-end test | a test that drives the real server over a socket |
| ephemeral port | a free port chosen by the operating system |
| client | the code that sends an HTTP request |
| cookie jar | a client-side store that keeps cookies between requests |
| concurrency | more than one task making progress in the same period |
| `spawn` | start a task on the runtime |
| `Send` | safe to move between threads |
| `'static` | does not borrow from a shorter-lived scope |

## Add the test dependencies

```console
$ cargo add --dev reqwest --no-default-features --features form
$ cargo add --dev tempfile
```

`reqwest` is the HTTP client. Turning off its default TLS stack keeps the build
small; the tests only speak plain HTTP to `127.0.0.1`. The `form` feature adds
the `.form(...)` helper that encodes a POST body like a browser.

## The behavior

A real server answers `GET /health`, and a create followed by a list shows the
task. The same app also survives a restart, escapes HTML, and accepts twenty
writes at once.

Start with the harness in `tests/e2e.rs`:

<!-- verify: tests/e2e.rs -->
```rust title="tests/e2e.rs"
struct TestApp {
    addr: SocketAddr,
    client: Client,
    handle: JoinHandle<()>,
}
```

The file starts with the imports and the struct:

<!-- verify: tests/e2e.rs -->
```rust title="tests/e2e.rs"
use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::Duration;

use reqwest::redirect::Policy;
use reqwest::{Client, Response, StatusCode};
use tempfile::TempDir;
use tokio::task::JoinHandle;
```

<!-- verify: tests/e2e.rs -->
```rust title="tests/e2e.rs"
struct TestApp {
    addr: SocketAddr,
    client: Client,
    handle: JoinHandle<()>,
}
```

The struct holds the address, the client, and the task handle. Small methods
keep the tests readable:

<!-- verify: tests/e2e.rs -->
```rust title="tests/e2e.rs"
impl TestApp {
    fn url(&self, path: &str) -> String {
        format!("http://{}{}", self.addr, path)
    }

    async fn get(&self, path: &str) -> Response {
        self.client.get(self.url(path)).send().await.unwrap()
    }

    async fn get_text(&self, path: &str) -> String {
        self.get(path).await.text().await.unwrap()
    }

    async fn post_form(&self, path: &str, title: &str) -> Response {
        self.client
            .post(self.url(path))
            .form(&[("title", title)])
            .send()
            .await
            .unwrap()
    }

    async fn post(&self, path: &str) -> Response {
        self.client.post(self.url(path)).send().await.unwrap()
    }
}
```

The temporary database helper returns both the directory and the path, so the
directory stays alive for the test:

<!-- verify: tests/e2e.rs -->
```rust title="tests/e2e.rs"
fn temp_db() -> (TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("todos.db");
    (dir, path)
}
```

Dropping the struct aborts the server task:

<!-- verify: tests/e2e.rs -->
```rust title="tests/e2e.rs"
impl Drop for TestApp {
    fn drop(&mut self) {
        self.handle.abort();
    }
}
```

`abort` schedules cancellation. The task stops at its next await point, and the
pool is dropped when the task actually ends. The test keeps its short sleep for
that reason.

The spawn helper:

<!-- verify: tests/e2e.rs -->
```rust title="tests/e2e.rs"
async fn spawn_app(db_path: PathBuf) -> TestApp {
    let pool = todo_web::db::init(&db_path).await.unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    let handle = tokio::spawn(async move {
        axum::serve(listener, todo_web::app(pool)).await.unwrap();
    });

    let client = Client::builder().redirect(Policy::none()).build().unwrap();

    TestApp {
        addr,
        client,
        handle,
    }
}
```

Port `0` asks the operating system for a free port. `local_addr()` reports the
one it chose. `tokio::spawn` starts the server task; the closure takes ownership
of the listener and the pool, which is why it is `move`.

The client disables redirects. The tests want to see the `303` and its
`Location` header, not the page after the browser follows it. A client that
follows redirects would hide the very behavior under test.

## The first outside test

<!-- verify: tests/e2e.rs -->
```rust title="tests/e2e.rs"
#[tokio::test]
async fn health_returns_ok() {
    let (_dir, db) = temp_db();
    let app = spawn_app(db).await;

    let response = app.get("/health").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(response.text().await.unwrap(), "ok");
}
```

`temp_db` creates a `TempDir` and a path inside it. The `TempDir` is bound to
`_dir` for the life of the test; if it were dropped early, the database file
would disappear under the running server.

Run it:

```console
$ cargo test --test e2e health_returns_ok
running 1 test
test health_returns_ok ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 11 filtered out; finished in 0.00s
```

One test proves the harness; the rest prove behavior.

## The full matrix

The reference file already contains twelve tests. They cover:

| Test | What it proves |
|---|---|
| `health_returns_ok` | the process answers |
| `index_shows_empty_state_and_form` | the page renders |
| `create_redirects_then_lists_task` | PRG works |
| `invalid_titles_are_rejected_with_422` | validation keeps the draft |
| `toggle_flips_done_state` | done is reversible |
| `delete_removes_task_and_missing_ids_are_404` | delete is honest |
| `filters_return_matching_subsets` | query parsing and `400` |
| `edit_form_prefills_and_update_persists` | edit round trip |
| `titles_are_html_escaped` | user text cannot inject HTML |
| `data_survives_a_server_restart` | SQLite persistence |
| `concurrent_creates_lose_no_writes` | tokio plus SQLite under load |
| `unknown_routes_are_404_and_wrong_methods_are_405` | routing edges |

The escaping test is worth reading in full:

<!-- verify: tests/e2e.rs -->
```rust title="tests/e2e.rs"
#[tokio::test]
async fn titles_are_html_escaped() {
    let (_dir, db) = temp_db();
    let app = spawn_app(db).await;
    let payload = "<script>alert(1)</script>";
    app.post_form("/todos", payload).await;

    let body = app.get_text("/").await;
    assert!(body.contains("&#60;script&#62;alert(1)&#60;/script&#62;"));
    assert!(!body.contains(payload));
}
```

Askama escapes `<` and `>` to numeric entities. The test checks both the escaped
form and the absence of the raw payload, so a regression in either direction
fails.

The restart test uses the same database path twice:

<!-- verify: tests/e2e.rs -->
```rust title="tests/e2e.rs"
#[tokio::test]
async fn data_survives_a_server_restart() {
    let (_dir, db) = temp_db();

    {
        let app = spawn_app(db.clone()).await;
        app.post_form("/todos", "persisted task").await;
    }

    tokio::time::sleep(Duration::from_millis(100)).await;

    let app = spawn_app(db).await;
    assert!(app.get_text("/").await.contains("persisted task"));
}
```

The inner block drops the first app, which aborts its task and closes the pool.
The short sleep gives the operating system a moment to release the file. Then a
new app opens the same database and finds the row.

## Twenty writes at once

<!-- verify: tests/e2e.rs -->
```rust title="tests/e2e.rs"
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_creates_lose_no_writes() {
    let (_dir, db) = temp_db();
    let app = spawn_app(db).await;

    let mut set = tokio::task::JoinSet::new();
    for i in 0..20 {
        let client = app.client.clone();
        let url = app.url("/todos");
        set.spawn(async move {
            client
                .post(url)
                .form(&[("title", format!("concurrent-{i}"))])
                .send()
                .await
                .unwrap()
                .status()
        });
    }

    while let Some(result) = set.join_next().await {
        assert_eq!(result.unwrap(), StatusCode::SEE_OTHER);
    }

    let body = app.get_text("/").await;
    for i in 0..20 {
        assert!(
            body.contains(&format!("concurrent-{i}")),
            "missing concurrent-{i}"
        );
    }
}
```

`#[tokio::test(flavor = "multi_thread")]` gives the test a runtime with worker
threads, so the writes actually overlap. `JoinSet` owns the spawned tasks and
collects their results. Each task clones the client and the URL; `spawn` needs
`'static` data, so it cannot borrow the test's locals.

The server handles each POST in its own task. SQLite serialises the writes, the
busy timeout waits for the lock, and every row lands. If one write were lost,
the final list would be short and the loop would report which title is missing.

## Run the whole suite

```console
$ cargo test --test e2e
running 12 tests
test concurrent_creates_lose_no_writes ... ok
test create_redirects_then_lists_task ... ok
test data_survives_a_server_restart ... ok
test delete_removes_task_and_missing_ids_are_404 ... ok
test edit_form_prefills_and_update_persists ... ok
test filters_return_matching_subsets ... ok
test health_returns_ok ... ok
test index_shows_empty_state_and_form ... ok
test invalid_titles_are_rejected_with_422 ... ok
test titles_are_html_escaped ... ok
test toggle_flips_done_state ... ok
test unknown_routes_are_404_and_wrong_methods_are_405 ... ok

test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
```

The exact duration will differ. The count should be twelve.

## If something went wrong

**`Address already in use`**: the tests bind port `0`, so this usually means an
old server is still running on the app's default port. Stop it; the tests do not
use 3000.

**`database is locked`**: two tests shared a database file. Each `temp_db()`
must create its own directory.

**`future is not Send`**: a value that is not safe to move across threads is held
across an `.await`. In the harness, everything moved into the task is owned:
the listener, the pool, and the client.

**The restart test is flaky**: the first server was not given a moment to release
the file. Keep the small sleep and reopen the *same* path; a separate file would
be empty and defeat the test.

## Save this step

```console
$ git add Cargo.toml Cargo.lock tests/e2e.rs
$ git commit -m "Add end-to-end tests"
```

The working state is saved.

## Going deeper

<details>
<summary>What does `Send + 'static` mean in a spawn error?</summary>

`tokio::spawn` may run the future on another worker thread, so everything it
captures must be safe to move between threads (`Send`) and must not borrow from
the caller's stack (`'static`). Cloning an `Arc` or a pool into the task is the
usual fix. The compiler names the offending value; start there.

</details>

The app is proven from outside. Next, it gets a UI that behaves on a phone.

Next: [make it usable](/learn-rust-web/part-5/make-it-usable/).
