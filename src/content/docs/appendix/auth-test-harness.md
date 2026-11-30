---
title: Auth test harness
description: The TestApp, Browser, and RecordingMailer helpers used by the accounts chapters.
---

The accounts chapters show the assertion under discussion, not a standalone test
file. This page is the harness those snippets call. It mirrors
`reference/todo-web-auth/tests/auth.rs`.

## The app and mailer

```rust
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use reqwest::redirect::Policy;
use reqwest::{Client, Response, StatusCode};
use tempfile::TempDir;
use todo_web_auth::{Config, Mailer, app_with};
use tokio::task::JoinHandle;

#[derive(Clone, Default)]
struct RecordingMailer {
    sent: Arc<Mutex<Vec<(String, String)>>>,
}

impl Mailer for RecordingMailer {
    fn send_password_reset(&self, to: &str, link: &str) -> anyhow::Result<()> {
        self.sent.lock().unwrap().push((to.to_string(), link.to_string()));
        Ok(())
    }
}

struct TestApp {
    addr: SocketAddr,
    pool: sqlx::SqlitePool,
    mail: Arc<Mutex<Vec<(String, String)>>>,
    handle: JoinHandle<()>,
    _dir: TempDir,
}

impl TestApp {
    fn browser(&self) -> Browser { /* builds a cookie-store client */ }
    fn mails(&self) -> Vec<(String, String)> { self.mail.lock().unwrap().clone() }
}

async fn spawn_app() -> TestApp {
    // tempdir + db::init + listener on 127.0.0.1:0
    // app_with(pool, Config { ..., csrf_secret }, Arc::new(RecordingMailer))
    // axum::serve(listener, app.into_make_service_with_connect_info::<SocketAddr>())
    todo!()
}
```

`spawn_app` uses `into_make_service_with_connect_info`, because the rate limiter
keys by client IP. `Config` carries `BASE_URL`, `SECURE_COOKIES`, and
`CSRF_SECRET`.

## The browser

```rust
struct Browser {
    addr: SocketAddr,
    client: Client,
}

impl Browser {
    fn url(&self, path: &str) -> String {
        format!("http://{}{}", self.addr, path)
    }

    async fn get(&self, path: &str) -> Response {
        self.client.get(self.url(path)).send().await.unwrap()
    }

    async fn csrf(&self, path: &str) -> String {
        extract_csrf(&self.get(path).await.text().await.unwrap())
    }

    async fn signup(&self, email: &str, password: &str) -> Response {
        let csrf = self.csrf("/signup").await;
        self.client
            .post(self.url("/signup"))
            .form(&[("email", email), ("password", password), ("csrf", csrf.as_str())])
            .send()
            .await
            .unwrap()
    }

    async fn register(&self, email: &str, password: &str) -> Response {
        let response = self.signup(email, password).await;
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        let csrf = self.csrf("/login").await;
        self.login(email, password, &csrf).await
    }

    async fn login(&self, email: &str, password: &str, csrf: &str) -> Response {
        self.client
            .post(self.url("/login"))
            .form(&[("email", email), ("password", password), ("csrf", csrf)])
            .send()
            .await
            .unwrap()
    }

    async fn add_todo(&self, title: &str) -> Response {
        let csrf = self.csrf("/").await;
        self.client
            .post(self.url("/todos"))
            .form(&[("title", title), ("csrf", csrf.as_str())])
            .send()
            .await
            .unwrap()
    }
}

fn extract_csrf(body: &str) -> String {
    let marker = "name=\"csrf\" value=\"";
    let start = body.find(marker).expect("csrf input") + marker.len();
    let end = body[start..].find('"').expect("closing quote") + start;
    body[start..end].to_string()
}
```

`signup` creates the account and redirects to `/login`; it does not log in.
`register` is `signup` plus `login` for tests that need a session. This is the
distinction that keeps signup from revealing whether an email already exists.

## Reset flow

```rust
async fn request_reset_link(app: &TestApp, browser: &Browser, email: &str) -> String {
    let csrf = browser.csrf("/forgot-password").await;
    let response = browser
        .client
        .post(browser.url("/forgot-password"))
        .form(&[("email", email), ("csrf", csrf.as_str())])
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    app.mails().last().expect("reset mail").1.clone()
}
```

The recording mailer gives the test the exact link without printing a token in
production logs. `request_reset_link` returns the URL; the test extracts the
final path segment as the token.

## Reading the chapter snippets

When a chapter writes `signup(&app, ...)`, read it as
`app.browser().signup(...)`. When it needs a signed-in browser, it means
`register`. The full assertions, IDs, and imports are in
`reference/todo-web-auth/tests/auth.rs`.
