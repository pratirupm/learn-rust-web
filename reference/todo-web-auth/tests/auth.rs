use std::net::SocketAddr;
use std::sync::{Arc, Mutex};

use reqwest::redirect::Policy;
use reqwest::{Client, Response, StatusCode};
use tempfile::TempDir;
use todo_web_auth::{Config, Mailer, app_with};
use tokio::task::JoinHandle;

const PASSWORD: &str = "correct horse battery";
const NEW_PASSWORD: &str = "a brand new password";
const GENERIC_RESET_MESSAGE: &str = "If that email exists, a reset link has been generated.";
const INVALID_RESET_MESSAGE: &str = "This reset link is invalid or has expired.";

#[derive(Clone, Default)]
struct RecordingMailer {
    sent: Arc<Mutex<Vec<(String, String)>>>,
}

impl Mailer for RecordingMailer {
    fn send_password_reset(&self, to: &str, link: &str) -> anyhow::Result<()> {
        self.sent
            .lock()
            .unwrap()
            .push((to.to_string(), link.to_string()));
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
    fn browser(&self) -> Browser {
        Browser {
            addr: self.addr,
            client: Client::builder()
                .redirect(Policy::none())
                .cookie_store(true)
                .build()
                .unwrap(),
        }
    }

    fn mails(&self) -> Vec<(String, String)> {
        self.mail.lock().unwrap().clone()
    }
}

impl Drop for TestApp {
    fn drop(&mut self) {
        self.handle.abort();
    }
}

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

    async fn get_text(&self, path: &str) -> String {
        self.get(path).await.text().await.unwrap()
    }

    async fn post_form(&self, path: &str, fields: &[(&str, &str)]) -> Response {
        self.client
            .post(self.url(path))
            .form(fields)
            .send()
            .await
            .unwrap()
    }

    async fn csrf(&self, path: &str) -> String {
        extract_csrf(&self.get_text(path).await)
    }

    async fn signup(&self, email: &str, password: &str) -> Response {
        let csrf = self.csrf("/signup").await;
        self.post_form(
            "/signup",
            &[
                ("email", email),
                ("password", password),
                ("csrf", csrf.as_str()),
            ],
        )
        .await
    }

    async fn register(&self, email: &str, password: &str) -> Response {
        let response = self.signup(email, password).await;
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
        let csrf = self.csrf("/login").await;
        self.login(email, password, &csrf).await
    }

    async fn login(&self, email: &str, password: &str, csrf: &str) -> Response {
        self.post_form(
            "/login",
            &[("email", email), ("password", password), ("csrf", csrf)],
        )
        .await
    }

    async fn logout(&self) -> Response {
        let csrf = self.csrf("/").await;
        self.post_form("/logout", &[("csrf", csrf.as_str())]).await
    }

    async fn add_todo(&self, title: &str) -> Response {
        let csrf = self.csrf("/").await;
        self.post_form("/todos", &[("title", title), ("csrf", csrf.as_str())])
            .await
    }
}

async fn spawn_app() -> TestApp {
    spawn_app_with_secure(false).await
}

async fn spawn_app_with_secure(secure_cookies: bool) -> TestApp {
    let dir = tempfile::tempdir().unwrap();
    let pool = todo_web_auth::db::init(&dir.path().join("todos.db"))
        .await
        .unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let config = Config {
        base_url: if secure_cookies {
            format!("https://{addr}")
        } else {
            format!("http://{addr}")
        },
        secure_cookies,
        csrf_secret: "test-csrf-secret".to_string(),
    };
    let mail = Arc::new(Mutex::new(Vec::new()));
    let mailer = RecordingMailer { sent: mail.clone() };
    let app = app_with(pool.clone(), config, Arc::new(mailer));

    let handle = tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<std::net::SocketAddr>(),
        )
        .await
        .unwrap();
    });

    TestApp {
        addr,
        pool,
        mail,
        handle,
        _dir: dir,
    }
}

fn extract_csrf(body: &str) -> String {
    let marker = "name=\"csrf\" value=\"";
    let start = body.find(marker).expect("csrf input") + marker.len();
    let end = body[start..].find('"').expect("closing quote") + start;
    body[start..end].to_string()
}

fn location(response: &Response) -> &str {
    response
        .headers()
        .get(reqwest::header::LOCATION)
        .unwrap()
        .to_str()
        .unwrap()
}

fn set_cookie(response: &Response) -> &str {
    response
        .headers()
        .get(reqwest::header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap()
}

fn reset_token(link: &str) -> String {
    link.rsplit('/').next().unwrap().to_string()
}

async fn request_reset_link(app: &TestApp, browser: &Browser, email: &str) -> String {
    let csrf = browser.csrf("/forgot-password").await;
    let response = browser
        .post_form(
            "/forgot-password",
            &[("email", email), ("csrf", csrf.as_str())],
        )
        .await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = response.text().await.unwrap();
    assert!(body.contains(GENERIC_RESET_MESSAGE));

    app.mails()
        .last()
        .expect("reset email was recorded")
        .1
        .clone()
}

#[tokio::test]
async fn signup_creates_user_and_redirects_to_login() {
    let app = spawn_app().await;
    let browser = app.browser();

    let response = browser.signup(" Alice@Example.com ", PASSWORD).await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(location(&response), "/login");

    let sessions: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sessions")
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert_eq!(sessions, 0);

    let csrf = browser.csrf("/login").await;
    let response = browser.login("alice@example.com", PASSWORD, &csrf).await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    let cookie = set_cookie(&response);
    assert!(cookie.contains("session="));
    assert!(cookie.contains("HttpOnly"));
    assert!(cookie.contains("SameSite=Lax"));

    let body = browser.get_text("/").await;
    assert!(body.contains("alice@example.com"));
    assert!(body.contains("Nothing here yet."));

    let users: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&app.pool)
        .await
        .unwrap();
    let sessions: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sessions")
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert_eq!(users, 1);
    assert_eq!(sessions, 1);
}

#[tokio::test]
async fn duplicate_email_is_rejected_generically() {
    let app = spawn_app().await;
    let browser = app.browser();

    assert_eq!(
        browser.signup("dup@example.com", PASSWORD).await.status(),
        StatusCode::SEE_OTHER
    );

    let response = browser.signup(" DUP@example.com ", PASSWORD).await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(location(&response), "/login");

    let users: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert_eq!(users, 1);
}

#[tokio::test]
async fn weak_password_is_rejected_with_422() {
    let app = spawn_app().await;
    let browser = app.browser();

    let response = browser.signup("weak@example.com", "too short").await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        response
            .text()
            .await
            .unwrap()
            .contains("Password must be at least 12 characters.")
    );

    assert_eq!(browser.get("/").await.status(), StatusCode::SEE_OTHER);
}

#[tokio::test]
async fn login_failure_is_generic_and_success_creates_a_session() {
    let app = spawn_app().await;
    let browser = app.browser();

    assert_eq!(
        browser
            .register("login@example.com", PASSWORD)
            .await
            .status(),
        StatusCode::SEE_OTHER
    );
    assert_eq!(browser.logout().await.status(), StatusCode::SEE_OTHER);

    let csrf = browser.csrf("/login").await;
    let failure = browser
        .login("login@example.com", "wrong password", &csrf)
        .await;
    assert_eq!(failure.status(), StatusCode::UNAUTHORIZED);
    assert!(
        failure
            .text()
            .await
            .unwrap()
            .contains("Invalid email or password.")
    );

    let unknown = browser
        .login("nobody@example.com", "wrong password", &csrf)
        .await;
    assert_eq!(unknown.status(), StatusCode::UNAUTHORIZED);
    assert!(
        unknown
            .text()
            .await
            .unwrap()
            .contains("Invalid email or password.")
    );

    let success = browser.login("login@example.com", PASSWORD, &csrf).await;
    assert_eq!(success.status(), StatusCode::SEE_OTHER);
    assert_eq!(location(&success), "/");
    assert!(browser.get_text("/").await.contains("login@example.com"));
}

#[tokio::test]
async fn login_is_rate_limited_after_five_failures() {
    let app = spawn_app().await;
    let browser = app.browser();

    assert_eq!(
        browser
            .register("limited@example.com", PASSWORD)
            .await
            .status(),
        StatusCode::SEE_OTHER
    );
    assert_eq!(browser.logout().await.status(), StatusCode::SEE_OTHER);

    let csrf = browser.csrf("/login").await;
    for _ in 0..5 {
        let response = browser
            .login("limited@example.com", "wrong password", &csrf)
            .await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    let response = browser.login("limited@example.com", PASSWORD, &csrf).await;
    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(response.text().await.unwrap().contains("too many attempts"));
}

#[tokio::test]
async fn logout_deletes_the_session_and_clears_the_cookie() {
    let app = spawn_app().await;
    let browser = app.browser();

    assert_eq!(
        browser
            .register("logout@example.com", PASSWORD)
            .await
            .status(),
        StatusCode::SEE_OTHER
    );

    let response = browser.logout().await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(location(&response), "/login");
    assert!(set_cookie(&response).contains("Max-Age=0"));

    let sessions: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sessions")
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert_eq!(sessions, 0);
    assert_eq!(browser.get("/").await.status(), StatusCode::SEE_OTHER);
}

#[tokio::test]
async fn expired_sessions_are_rejected_and_removed() {
    let app = spawn_app().await;
    let browser = app.browser();

    assert_eq!(
        browser
            .register("expired-session@example.com", PASSWORD)
            .await
            .status(),
        StatusCode::SEE_OTHER
    );

    sqlx::query("UPDATE sessions SET expires_at = 0")
        .execute(&app.pool)
        .await
        .unwrap();

    let response = browser.get("/").await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(location(&response), "/login");

    let sessions: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sessions")
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert_eq!(sessions, 0);
}

#[tokio::test]
async fn protected_pages_redirect_anonymous_users_to_login() {
    let app = spawn_app().await;
    let browser = app.browser();

    let response = browser.get("/").await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(location(&response), "/login");

    let response = browser.get("/todos/1/edit").await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(location(&response), "/login");

    assert_eq!(browser.get("/health").await.status(), StatusCode::OK);
}

#[tokio::test]
async fn users_cannot_modify_another_users_todo() {
    let app = spawn_app().await;
    let alice = app.browser();
    let bob = app.browser();

    assert_eq!(
        alice.register("alice@example.com", PASSWORD).await.status(),
        StatusCode::SEE_OTHER
    );
    assert_eq!(
        alice.add_todo("alice secret").await.status(),
        StatusCode::SEE_OTHER
    );

    assert_eq!(
        bob.register("bob@example.com", PASSWORD).await.status(),
        StatusCode::SEE_OTHER
    );
    assert!(!bob.get_text("/").await.contains("alice secret"));

    let csrf = bob.csrf("/").await;
    let toggle = bob
        .post_form("/todos/1/toggle", &[("csrf", csrf.as_str())])
        .await;
    assert_eq!(toggle.status(), StatusCode::NOT_FOUND);

    let delete = bob
        .post_form("/todos/1/delete", &[("csrf", csrf.as_str())])
        .await;
    assert_eq!(delete.status(), StatusCode::NOT_FOUND);

    assert_eq!(
        bob.get("/todos/1/edit").await.status(),
        StatusCode::NOT_FOUND
    );

    let update = bob
        .post_form("/todos/1", &[("title", "stolen"), ("csrf", csrf.as_str())])
        .await;
    assert_eq!(update.status(), StatusCode::NOT_FOUND);

    let alice_page = alice.get_text("/").await;
    assert!(alice_page.contains("alice secret"));
    assert!(!alice_page.contains("stolen"));
}

#[tokio::test]
async fn csrf_missing_or_invalid_is_forbidden() {
    let app = spawn_app().await;
    let browser = app.browser();

    let missing_login = browser
        .post_form(
            "/login",
            &[("email", "csrf@example.com"), ("password", PASSWORD)],
        )
        .await;
    assert_eq!(missing_login.status(), StatusCode::FORBIDDEN);

    let csrf = browser.csrf("/login").await;
    let wrong_token = format!("{csrf}wrong");
    let invalid_login = browser
        .post_form(
            "/login",
            &[
                ("email", "csrf@example.com"),
                ("password", PASSWORD),
                ("csrf", wrong_token.as_str()),
            ],
        )
        .await;
    assert_eq!(invalid_login.status(), StatusCode::FORBIDDEN);

    assert_eq!(
        browser
            .register("csrf@example.com", PASSWORD)
            .await
            .status(),
        StatusCode::SEE_OTHER
    );

    let missing_todo = browser
        .post_form("/todos", &[("title", "csrf secret")])
        .await;
    assert_eq!(missing_todo.status(), StatusCode::FORBIDDEN);

    let invalid_todo = browser
        .post_form(
            "/todos",
            &[("title", "csrf secret"), ("csrf", "not-the-token")],
        )
        .await;
    assert_eq!(invalid_todo.status(), StatusCode::FORBIDDEN);
    assert!(!browser.get_text("/").await.contains("csrf secret"));
}

#[tokio::test]
async fn forgot_password_is_generic_for_unknown_email_and_sends_no_mail() {
    let app = spawn_app().await;
    let browser = app.browser();

    let csrf = browser.csrf("/forgot-password").await;
    let response = browser
        .post_form(
            "/forgot-password",
            &[("email", "missing@example.com"), ("csrf", csrf.as_str())],
        )
        .await;

    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        response
            .text()
            .await
            .unwrap()
            .contains(GENERIC_RESET_MESSAGE)
    );
    assert!(app.mails().is_empty());
}

#[tokio::test]
async fn password_reset_changes_password_and_deletes_sessions() {
    let app = spawn_app().await;
    let browser = app.browser();

    assert_eq!(
        browser
            .register("reset@example.com", PASSWORD)
            .await
            .status(),
        StatusCode::SEE_OTHER
    );

    let link = request_reset_link(&app, &browser, "reset@example.com").await;
    let mails = app.mails();
    assert_eq!(mails.len(), 1);
    assert_eq!(mails[0].0, "reset@example.com");
    assert!(link.starts_with(&format!("http://{}", app.addr)));

    let token = reset_token(&link);
    let path = format!("/reset-password/{token}");
    let response = browser.get(&path).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get(reqwest::header::CACHE_CONTROL)
            .unwrap(),
        "no-store"
    );
    assert_eq!(
        response
            .headers()
            .get(reqwest::header::REFERRER_POLICY)
            .unwrap(),
        "no-referrer"
    );

    let body = response.text().await.unwrap();
    let csrf = extract_csrf(&body);
    let response = browser
        .post_form(
            &path,
            &[("password", NEW_PASSWORD), ("csrf", csrf.as_str())],
        )
        .await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(location(&response), "/login");

    assert_eq!(browser.get("/").await.status(), StatusCode::SEE_OTHER);
    let sessions: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sessions WHERE user_id = 1")
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert_eq!(sessions, 0);

    let csrf = browser.csrf("/login").await;
    let old_password = browser.login("reset@example.com", PASSWORD, &csrf).await;
    assert_eq!(old_password.status(), StatusCode::UNAUTHORIZED);

    let new_password = browser
        .login("reset@example.com", NEW_PASSWORD, &csrf)
        .await;
    assert_eq!(new_password.status(), StatusCode::SEE_OTHER);
    assert!(browser.get_text("/").await.contains("reset@example.com"));
}

#[tokio::test]
async fn reset_token_is_single_use() {
    let app = spawn_app().await;
    let browser = app.browser();

    assert_eq!(
        browser
            .register("single@example.com", PASSWORD)
            .await
            .status(),
        StatusCode::SEE_OTHER
    );
    let link = request_reset_link(&app, &browser, "single@example.com").await;
    let token = reset_token(&link);
    let path = format!("/reset-password/{token}");
    let csrf = browser.csrf(&path).await;

    let response = browser
        .post_form(
            &path,
            &[("password", NEW_PASSWORD), ("csrf", csrf.as_str())],
        )
        .await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);

    let response = browser.get(&path).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert!(
        response
            .text()
            .await
            .unwrap()
            .contains(INVALID_RESET_MESSAGE)
    );

    let csrf = browser.csrf("/login").await;
    let response = browser
        .post_form(&path, &[("password", PASSWORD), ("csrf", csrf.as_str())])
        .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn expired_reset_token_is_rejected() {
    let app = spawn_app().await;
    let browser = app.browser();

    assert_eq!(
        browser
            .register("expired@example.com", PASSWORD)
            .await
            .status(),
        StatusCode::SEE_OTHER
    );
    let link = request_reset_link(&app, &browser, "expired@example.com").await;
    let token = reset_token(&link);
    let path = format!("/reset-password/{token}");

    sqlx::query("UPDATE password_reset_tokens SET expires_at = 0")
        .execute(&app.pool)
        .await
        .unwrap();

    let response = browser.get(&path).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert!(
        response
            .text()
            .await
            .unwrap()
            .contains(INVALID_RESET_MESSAGE)
    );

    let csrf = browser.csrf("/login").await;
    let response = browser
        .post_form(
            &path,
            &[("password", NEW_PASSWORD), ("csrf", csrf.as_str())],
        )
        .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn forgot_password_is_rate_limited() {
    let app = spawn_app().await;
    let browser = app.browser();
    let csrf = browser.csrf("/forgot-password").await;

    for _ in 0..5 {
        let response = browser
            .post_form(
                "/forgot-password",
                &[("email", "unknown@example.com"), ("csrf", csrf.as_str())],
            )
            .await;
        assert_eq!(response.status(), StatusCode::OK);
    }

    let response = browser
        .post_form(
            "/forgot-password",
            &[("email", "unknown@example.com"), ("csrf", csrf.as_str())],
        )
        .await;
    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
    assert!(app.mails().is_empty());
}

#[tokio::test]
async fn security_headers_are_present() {
    let app = spawn_app().await;
    let response = app.browser().get("/health").await;
    assert_eq!(response.status(), StatusCode::OK);

    let headers = response.headers();
    assert_eq!(
        headers
            .get(reqwest::header::CONTENT_SECURITY_POLICY)
            .unwrap(),
        "default-src 'self'; style-src 'self'; img-src 'self' data:; form-action 'self'; frame-ancestors 'none'; base-uri 'none'"
    );
    assert_eq!(
        headers
            .get(reqwest::header::X_CONTENT_TYPE_OPTIONS)
            .unwrap(),
        "nosniff"
    );
    assert_eq!(
        headers.get(reqwest::header::REFERRER_POLICY).unwrap(),
        "no-referrer"
    );
    assert_eq!(
        headers.get(reqwest::header::X_FRAME_OPTIONS).unwrap(),
        "DENY"
    );
    assert_eq!(
        headers.get("permissions-policy").unwrap(),
        "camera=(), microphone=(), geolocation=()"
    );
    assert!(
        headers
            .get(reqwest::header::STRICT_TRANSPORT_SECURITY)
            .is_none()
    );
}

#[tokio::test]
async fn hsts_is_sent_for_an_https_base_url() {
    let app = spawn_app_with_secure(true).await;
    let response = app.browser().get("/health").await;

    assert_eq!(
        response
            .headers()
            .get(reqwest::header::STRICT_TRANSPORT_SECURITY)
            .unwrap(),
        "max-age=31536000; includeSubDomains"
    );
}

#[tokio::test]
async fn pico_css_is_served_from_static() {
    let app = spawn_app().await;
    let response = app.browser().get("/static/pico.min.css").await;

    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("text/css")
    );
    let body = response.text().await.unwrap();
    assert!(body.contains("Pico CSS"));
    assert!(body.contains("--pico-"));
}

#[tokio::test]
async fn titles_are_html_escaped() {
    let app = spawn_app().await;
    let browser = app.browser();

    assert_eq!(
        browser.register("xss@example.com", PASSWORD).await.status(),
        StatusCode::SEE_OTHER
    );
    let payload = "<script>alert(1)</script>";
    assert_eq!(
        browser.add_todo(payload).await.status(),
        StatusCode::SEE_OTHER
    );

    let body = browser.get_text("/").await;
    assert!(body.contains("&#60;script&#62;alert(1)&#60;/script&#62;"));
    assert!(!body.contains(payload));
}

#[tokio::test]
async fn password_hashes_are_argon2id_with_unique_salts() {
    let app = spawn_app().await;
    let browser = app.browser();
    browser.register("ada@example.com", PASSWORD).await;
    browser.register("bob@example.com", PASSWORD).await;

    let hashes: Vec<String> = sqlx::query_scalar("SELECT password_hash FROM users ORDER BY id")
        .fetch_all(&app.pool)
        .await
        .unwrap();

    assert_eq!(hashes.len(), 2);
    assert!(hashes[0].starts_with("$argon2id$"));
    assert_ne!(hashes[0], PASSWORD);
    assert_ne!(hashes[0], hashes[1]);
}

#[tokio::test]
async fn session_and_reset_tokens_are_stored_hashed() {
    let app = spawn_app().await;
    let browser = app.browser();
    let response = browser.register("ada@example.com", PASSWORD).await;
    let cookie = set_cookie(&response);
    let raw_session = cookie
        .split(';')
        .next()
        .unwrap()
        .strip_prefix("session=")
        .unwrap();

    let stored_session: String = sqlx::query_scalar("SELECT token_hash FROM sessions")
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert_ne!(stored_session, raw_session);
    assert_eq!(stored_session, todo_web_auth::auth::hash_token(raw_session));

    let link = request_reset_link(&app, &browser, "ada@example.com").await;
    let raw_reset = reset_token(&link);
    let stored_reset: String = sqlx::query_scalar("SELECT token_hash FROM password_reset_tokens")
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert_ne!(stored_reset, raw_reset);
    assert_eq!(stored_reset, todo_web_auth::auth::hash_token(&raw_reset));
}

#[tokio::test]
async fn sql_injection_title_is_stored_as_text() {
    let app = spawn_app().await;
    let browser = app.browser();
    browser.register("ada@example.com", PASSWORD).await;

    let title = "'; DROP TABLE todos; --";
    let response = browser.add_todo(title).await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);

    let body = browser.get_text("/").await;
    assert!(body.contains("DROP TABLE"));

    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM todos")
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert_eq!(count, 1);
}

#[tokio::test]
async fn secure_cookies_are_set_when_configured() {
    let app = spawn_app_with_secure(true).await;
    let browser = app.browser();
    let response = browser.register("ada@example.com", PASSWORD).await;

    let cookies = response
        .headers()
        .get_all(reqwest::header::SET_COOKIE)
        .iter()
        .map(|value| value.to_str().unwrap().to_string())
        .collect::<Vec<_>>();
    assert!(cookies.iter().any(|cookie| cookie.contains("Secure")));
}

#[tokio::test]
async fn login_rotates_the_session() {
    let app = spawn_app().await;
    let browser = app.browser();
    browser.register("ada@example.com", PASSWORD).await;

    let before: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sessions")
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert_eq!(before, 1);

    let csrf = browser.csrf("/login").await;
    let response = browser.login("ada@example.com", PASSWORD, &csrf).await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);

    let after: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sessions")
        .fetch_one(&app.pool)
        .await
        .unwrap();
    assert_eq!(after, 1, "old session should be deleted, not accumulated");
}

#[tokio::test]
async fn empty_csrf_cookie_is_rejected() {
    let app = spawn_app().await;
    let client = Client::builder().redirect(Policy::none()).build().unwrap();
    let response = client
        .post(format!("http://{}/login", app.addr))
        .header("cookie", "csrf=")
        .form(&[
            ("email", "ada@example.com"),
            ("password", PASSWORD),
            ("csrf", ""),
        ])
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn signup_is_rate_limited_by_ip() {
    let app = spawn_app().await;
    let browser = app.browser();

    for i in 0..20 {
        let response = browser
            .signup(&format!("signup-{i}@example.com"), PASSWORD)
            .await;
        assert_eq!(response.status(), StatusCode::SEE_OTHER);
    }

    let blocked = browser.signup("blocked@example.com", PASSWORD).await;
    assert_eq!(blocked.status(), StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn csrf_token_is_bound_to_the_session() {
    let app = spawn_app().await;
    let alice = app.browser();
    let bob = app.browser();
    alice.register("alice@example.com", PASSWORD).await;
    bob.register("bob@example.com", PASSWORD).await;

    let alice_csrf = alice.csrf("/").await;
    let stolen = bob
        .post_form(
            "/todos",
            &[("title", "stolen token"), ("csrf", alice_csrf.as_str())],
        )
        .await;
    assert_eq!(stolen.status(), StatusCode::FORBIDDEN);

    let bob_csrf = bob.csrf("/").await;
    let own = bob
        .post_form(
            "/todos",
            &[("title", "own token"), ("csrf", bob_csrf.as_str())],
        )
        .await;
    assert_eq!(own.status(), StatusCode::SEE_OTHER);
}
