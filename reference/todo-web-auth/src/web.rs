use std::sync::Arc;

use askama::Template;
use axum::extract::{ConnectInfo, Path, Query, Request, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Form, Router};
use serde::Deserialize;
use sqlx::SqlitePool;
use std::net::SocketAddr;
use tower_http::services::ServeDir;

use crate::auth::{self, CurrentUser};
use crate::db;
use crate::domain::{self, Counts, Filter, Todo};
use crate::error::{AppError, html};
use crate::mailer::{ConsoleMailer, Mailer};
use crate::rate_limit::RateLimiter;

const GENERIC_LOGIN_ERROR: &str = "Invalid email or password.";
const GENERIC_RESET_MESSAGE: &str = "If that email exists, a reset link has been generated.";
const INVALID_RESET_MESSAGE: &str = "This reset link is invalid or has expired.";
const INVALID_EMAIL_MESSAGE: &str = "Enter a valid email address.";

const DUMMY_PASSWORD_HASH: &str = "$argon2id$v=19$m=19456,t=2,p=1$DYIelRdX1QgMRNxrAWI1Yg$iqkS7ksRbc0fzU0bDK48Z3QzIg0499jwZEaicCGymvM";

const CONTENT_SECURITY_POLICY: &str = "default-src 'self'; style-src 'self'; img-src 'self' data:; form-action 'self'; frame-ancestors 'none'; base-uri 'none'";
const PERMISSIONS_POLICY: &str = "camera=(), microphone=(), geolocation=()";
const STATIC_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/static");

#[derive(Debug, Clone)]
pub struct Config {
    pub base_url: String,
    pub secure_cookies: bool,
    pub csrf_secret: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            base_url: "http://127.0.0.1:3000".to_string(),
            secure_cookies: false,
            csrf_secret: auth::random_token(),
        }
    }
}

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub config: Arc<Config>,
    pub mailer: Arc<dyn Mailer>,
    pub limiter: Arc<RateLimiter>,
}

#[derive(Template)]
#[template(path = "index.html")]
struct IndexPage {
    todos: Vec<Todo>,
    filter: String,
    counts: Counts,
    error: String,
    draft: String,
    current_email: String,
    csrf: String,
}

#[derive(Template)]
#[template(path = "edit.html")]
struct EditPage {
    todo: Todo,
    error: String,
    draft: String,
    current_email: String,
    csrf: String,
}

#[derive(Template)]
#[template(path = "signup.html")]
struct SignupPage {
    email: String,
    error: String,
    current_email: String,
    csrf: String,
}

#[derive(Template)]
#[template(path = "login.html")]
struct LoginPage {
    email: String,
    error: String,
    current_email: String,
    csrf: String,
}

#[derive(Template)]
#[template(path = "forgot.html")]
struct ForgotPage {
    email: String,
    message: String,
    current_email: String,
    csrf: String,
}

#[derive(Template)]
#[template(path = "reset.html")]
struct ResetPage {
    token: String,
    error: String,
    current_email: String,
    csrf: String,
}

#[derive(Template)]
#[template(path = "message.html")]
struct MessagePage {
    title: String,
    message: String,
    current_email: String,
    csrf: String,
}

#[derive(Debug, Deserialize)]
struct IndexQuery {
    filter: Option<Filter>,
}

#[derive(Debug, Deserialize)]
struct CsrfForm {
    #[serde(default)]
    csrf: String,
}

#[derive(Debug, Deserialize)]
struct TodoForm {
    #[serde(default)]
    csrf: String,
    title: String,
}

#[derive(Debug, Deserialize)]
struct SignupForm {
    #[serde(default)]
    csrf: String,
    email: String,
    password: String,
}

#[derive(Debug, Deserialize)]
struct LoginForm {
    #[serde(default)]
    csrf: String,
    email: String,
    password: String,
}

#[derive(Debug, Deserialize)]
struct ForgotForm {
    #[serde(default)]
    csrf: String,
    email: String,
}

#[derive(Debug, Deserialize)]
struct ResetForm {
    #[serde(default)]
    csrf: String,
    password: String,
}

pub fn router(pool: SqlitePool) -> Router {
    router_with(pool, Config::default(), Arc::new(ConsoleMailer))
}

pub fn router_with(pool: SqlitePool, config: Config, mailer: Arc<dyn Mailer>) -> Router {
    let state = AppState {
        pool,
        config: Arc::new(config),
        mailer,
        limiter: Arc::new(RateLimiter::new()),
    };

    Router::new()
        .route("/", get(index))
        .route("/todos", post(create))
        .route("/todos/{id}/toggle", post(toggle))
        .route("/todos/{id}/delete", post(delete))
        .route("/todos/{id}/edit", get(edit_form))
        .route("/todos/{id}", post(update))
        .route("/signup", get(signup_form).post(signup))
        .route("/login", get(login_form).post(login))
        .route("/logout", post(logout))
        .route("/forgot-password", get(forgot_form).post(forgot))
        .route("/reset-password/{token}", get(reset_form).post(reset))
        .route("/health", get(health))
        .nest_service("/static", ServeDir::new(STATIC_DIR))
        .fallback(not_found)
        .layer(middleware::from_fn_with_state(
            state.clone(),
            security_headers,
        ))
        .with_state(state)
}

async fn index(
    State(state): State<AppState>,
    user: CurrentUser,
    headers: HeaderMap,
    Query(query): Query<IndexQuery>,
) -> Result<Response, AppError> {
    let filter = query.filter.unwrap_or_default();
    let csrf = auth::csrf_token(&headers, &state.config.csrf_secret);
    let page = index_page(
        &state.pool,
        &user,
        &csrf,
        filter,
        String::new(),
        String::new(),
    )
    .await?;

    render(&page, StatusCode::OK, &csrf, &state.config)
}

async fn index_page(
    pool: &SqlitePool,
    user: &CurrentUser,
    csrf: &str,
    filter: Filter,
    error: String,
    draft: String,
) -> Result<IndexPage, AppError> {
    let todos = db::all(pool, user.id).await?;
    let counts = domain::counts(&todos);
    let todos = domain::apply_filter(todos, filter);

    Ok(IndexPage {
        todos,
        filter: filter.as_str().to_string(),
        counts,
        error,
        draft,
        current_email: user.email.clone(),
        csrf: csrf.to_string(),
    })
}

async fn create(
    State(state): State<AppState>,
    user: CurrentUser,
    headers: HeaderMap,
    Form(form): Form<TodoForm>,
) -> Result<Response, AppError> {
    auth::check_csrf(&headers, &state.config.csrf_secret, &form.csrf)?;
    let TodoForm { csrf, title } = form;

    match domain::validate_title(&title) {
        Ok(title) => {
            db::create(&state.pool, user.id, &title).await?;
            Ok(redirect("/"))
        }
        Err(message) => {
            let page = index_page(&state.pool, &user, &csrf, Filter::All, message, title).await?;
            render(
                &page,
                StatusCode::UNPROCESSABLE_ENTITY,
                &csrf,
                &state.config,
            )
        }
    }
}

async fn toggle(
    State(state): State<AppState>,
    user: CurrentUser,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Form(form): Form<CsrfForm>,
) -> Result<Response, AppError> {
    auth::check_csrf(&headers, &state.config.csrf_secret, &form.csrf)?;

    if db::toggle(&state.pool, user.id, id).await? {
        Ok(redirect("/"))
    } else {
        Err(AppError::NotFound)
    }
}

async fn delete(
    State(state): State<AppState>,
    user: CurrentUser,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Form(form): Form<CsrfForm>,
) -> Result<Response, AppError> {
    auth::check_csrf(&headers, &state.config.csrf_secret, &form.csrf)?;

    if db::delete(&state.pool, user.id, id).await? {
        Ok(redirect("/"))
    } else {
        Err(AppError::NotFound)
    }
}

async fn edit_form(
    State(state): State<AppState>,
    user: CurrentUser,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    let todo = db::get(&state.pool, user.id, id)
        .await?
        .ok_or(AppError::NotFound)?;
    let draft = todo.title.clone();
    let csrf = auth::csrf_token(&headers, &state.config.csrf_secret);
    let page = EditPage {
        todo,
        error: String::new(),
        draft,
        current_email: user.email,
        csrf: csrf.clone(),
    };

    render(&page, StatusCode::OK, &csrf, &state.config)
}

async fn update(
    State(state): State<AppState>,
    user: CurrentUser,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Form(form): Form<TodoForm>,
) -> Result<Response, AppError> {
    auth::check_csrf(&headers, &state.config.csrf_secret, &form.csrf)?;
    let TodoForm { csrf, title } = form;
    let todo = db::get(&state.pool, user.id, id)
        .await?
        .ok_or(AppError::NotFound)?;

    match domain::validate_title(&title) {
        Ok(title) => {
            if db::update_title(&state.pool, user.id, id, &title).await? {
                Ok(redirect("/"))
            } else {
                Err(AppError::NotFound)
            }
        }
        Err(message) => {
            let page = EditPage {
                todo,
                error: message,
                draft: title,
                current_email: user.email,
                csrf: csrf.clone(),
            };
            render(
                &page,
                StatusCode::UNPROCESSABLE_ENTITY,
                &csrf,
                &state.config,
            )
        }
    }
}

async fn signup_form(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let csrf = auth::csrf_token(&headers, &state.config.csrf_secret);
    let page = SignupPage {
        email: String::new(),
        error: String::new(),
        current_email: String::new(),
        csrf: csrf.clone(),
    };

    render(&page, StatusCode::OK, &csrf, &state.config)
}

async fn signup(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Form(form): Form<SignupForm>,
) -> Result<Response, AppError> {
    auth::check_csrf(&headers, &state.config.csrf_secret, &form.csrf)?;
    let SignupForm {
        csrf,
        email: input_email,
        password,
    } = form;

    let Some(email) = auth::normalize_email(&input_email) else {
        return signup_error(&state, &input_email, &csrf, INVALID_EMAIL_MESSAGE);
    };

    if let Err(message) = auth::validate_password(&password) {
        return signup_error(&state, &input_email, &csrf, &message);
    }

    if !state
        .limiter
        .check_and_record(&format!("signup:{}", addr.ip()), 20)
    {
        return Err(AppError::RateLimited);
    }

    let password_hash = auth::hash_password(password).await?;
    let now = auth::now_unix();
    match db::create_user(&state.pool, &email, &password_hash, now).await {
        Ok(_) => {}
        Err(error) if is_unique_violation(&error) => {}
        Err(error) => return Err(error.into()),
    }

    // The same response for a new and an existing email. Signup does not
    // create a session; the user signs in explicitly.
    Ok(redirect("/login"))
}

async fn login_form(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let csrf = auth::csrf_token(&headers, &state.config.csrf_secret);
    let page = LoginPage {
        email: String::new(),
        error: String::new(),
        current_email: String::new(),
        csrf: csrf.clone(),
    };

    render(&page, StatusCode::OK, &csrf, &state.config)
}

async fn login(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Form(form): Form<LoginForm>,
) -> Result<Response, AppError> {
    auth::check_csrf(&headers, &state.config.csrf_secret, &form.csrf)?;
    let LoginForm {
        csrf,
        email: input_email,
        password,
    } = form;

    let email =
        auth::normalize_email(&input_email).unwrap_or_else(|| input_email.trim().to_lowercase());
    let key = format!("login:{}:{email}", addr.ip());
    if state.limiter.is_limited(&key) {
        return Err(AppError::RateLimited);
    }

    let user = db::user_by_email(&state.pool, &email).await?;
    let password_ok = match &user {
        Some(user) => auth::verify_password(password, user.password_hash.clone()).await,
        None => {
            // Spend the same Argon2 work for an unknown email.
            auth::verify_password(password, DUMMY_PASSWORD_HASH.to_string()).await;
            false
        }
    };

    let Some(user) = user else {
        state.limiter.record(&key);
        return login_error(&state, &input_email, &csrf, GENERIC_LOGIN_ERROR);
    };

    if !password_ok {
        state.limiter.record(&key);
        return login_error(&state, &input_email, &csrf, GENERIC_LOGIN_ERROR);
    }

    if let Some(old_token) = auth::cookie_value(&headers, auth::SESSION_COOKIE) {
        db::delete_session(&state.pool, &auth::hash_token(&old_token)).await?;
    }

    start_session(&state, user.id).await
}

async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<CsrfForm>,
) -> Result<Response, AppError> {
    auth::check_csrf(&headers, &state.config.csrf_secret, &form.csrf)?;

    if let Some(token) = auth::cookie_value(&headers, auth::SESSION_COOKIE) {
        db::delete_session(&state.pool, &auth::hash_token(&token)).await?;
    }

    Ok(redirect_with_cookie(
        "/login",
        auth::clear_session_cookie(state.config.secure_cookies),
    ))
}

async fn forgot_form(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let csrf = auth::csrf_token(&headers, &state.config.csrf_secret);
    let page = ForgotPage {
        email: String::new(),
        message: String::new(),
        current_email: String::new(),
        csrf: csrf.clone(),
    };

    render(&page, StatusCode::OK, &csrf, &state.config)
}

async fn forgot(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Form(form): Form<ForgotForm>,
) -> Result<Response, AppError> {
    auth::check_csrf(&headers, &state.config.csrf_secret, &form.csrf)?;
    let ForgotForm { csrf, email } = form;

    let key = format!("forgot:{}:{}", addr.ip(), email.trim().to_lowercase());
    if !state.limiter.check_and_record(&key, 5) {
        return Err(AppError::RateLimited);
    }

    if let Some(email) = auth::normalize_email(&email)
        && let Some(user) = db::user_by_email(&state.pool, &email).await?
    {
        send_reset_link(&state, user.id, &email).await?;
    }

    let page = ForgotPage {
        email,
        message: GENERIC_RESET_MESSAGE.to_string(),
        current_email: String::new(),
        csrf: csrf.clone(),
    };

    render(&page, StatusCode::OK, &csrf, &state.config)
}

async fn send_reset_link(state: &AppState, user_id: i64, email: &str) -> Result<(), AppError> {
    let token = auth::random_token();
    let now = auth::now_unix();
    db::replace_password_reset(
        &state.pool,
        &auth::hash_token(&token),
        user_id,
        now + auth::RESET_TTL_SECONDS,
        now,
    )
    .await?;

    let link = format!(
        "{}/reset-password/{token}",
        state.config.base_url.trim_end_matches('/')
    );

    if let Err(error) = state.mailer.send_password_reset(email, &link) {
        tracing::error!(%error, "failed to send password reset email");
    }

    Ok(())
}

async fn reset_form(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(token): Path<String>,
) -> Result<Response, AppError> {
    let csrf = auth::csrf_token(&headers, &state.config.csrf_secret);
    let now = auth::now_unix();
    let token_hash = auth::hash_token(&token);
    let valid = db::reset_user(&state.pool, &token_hash, now)
        .await?
        .is_some();

    let response = if valid {
        let page = ResetPage {
            token,
            error: String::new(),
            current_email: String::new(),
            csrf: csrf.clone(),
        };
        render(&page, StatusCode::OK, &csrf, &state.config)?
    } else {
        invalid_reset_page(&state, &csrf)?
    };

    Ok(no_store(response))
}

async fn reset(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Path(token): Path<String>,
    Form(form): Form<ResetForm>,
) -> Result<Response, AppError> {
    auth::check_csrf(&headers, &state.config.csrf_secret, &form.csrf)?;
    if !state
        .limiter
        .check_and_record(&format!("reset:{}", addr.ip()), 10)
    {
        return Err(AppError::RateLimited);
    }
    let ResetForm { csrf, password } = form;

    let now = auth::now_unix();
    let token_hash = auth::hash_token(&token);
    let valid = db::reset_user(&state.pool, &token_hash, now)
        .await?
        .is_some();
    if !valid {
        return invalid_reset_page(&state, &csrf).map(no_store);
    }

    if let Err(message) = auth::validate_password(&password) {
        let page = ResetPage {
            token,
            error: message,
            current_email: String::new(),
            csrf: csrf.clone(),
        };
        let response = render(
            &page,
            StatusCode::UNPROCESSABLE_ENTITY,
            &csrf,
            &state.config,
        )?;
        return Ok(no_store(response));
    }

    let password_hash = auth::hash_password(password).await?;
    if db::reset_password(&state.pool, &token_hash, &password_hash, now).await? {
        Ok(no_store(redirect("/login")))
    } else {
        invalid_reset_page(&state, &csrf).map(no_store)
    }
}

async fn health() -> &'static str {
    "ok"
}

async fn not_found() -> impl IntoResponse {
    (StatusCode::NOT_FOUND, "not found")
}

fn signup_error(
    state: &AppState,
    email: &str,
    csrf: &str,
    message: &str,
) -> Result<Response, AppError> {
    let page = SignupPage {
        email: email.to_string(),
        error: message.to_string(),
        current_email: String::new(),
        csrf: csrf.to_string(),
    };

    render(&page, StatusCode::UNPROCESSABLE_ENTITY, csrf, &state.config)
}

fn login_error(
    state: &AppState,
    email: &str,
    csrf: &str,
    message: &str,
) -> Result<Response, AppError> {
    let page = LoginPage {
        email: email.to_string(),
        error: message.to_string(),
        current_email: String::new(),
        csrf: csrf.to_string(),
    };

    render(&page, StatusCode::UNAUTHORIZED, csrf, &state.config)
}

fn invalid_reset_page(state: &AppState, csrf: &str) -> Result<Response, AppError> {
    let page = MessagePage {
        title: "Reset link invalid".to_string(),
        message: INVALID_RESET_MESSAGE.to_string(),
        current_email: String::new(),
        csrf: csrf.to_string(),
    };

    render(&page, StatusCode::BAD_REQUEST, csrf, &state.config)
}

async fn start_session(state: &AppState, user_id: i64) -> Result<Response, AppError> {
    let token = auth::random_token();
    let now = auth::now_unix();
    db::create_session(
        &state.pool,
        &auth::hash_token(&token),
        user_id,
        now + auth::SESSION_TTL_SECONDS,
        now,
    )
    .await?;

    Ok(redirect_with_cookie(
        "/",
        auth::session_cookie(&token, state.config.secure_cookies),
    ))
}

fn is_unique_violation(error: &sqlx::Error) -> bool {
    matches!(error, sqlx::Error::Database(error) if error.is_unique_violation())
}

fn render<T: Template>(
    template: &T,
    status: StatusCode,
    csrf: &str,
    config: &Config,
) -> Result<Response, AppError> {
    let mut response = (status, html(template)?).into_response();
    let cookie = auth::csrf_cookie(csrf, config.secure_cookies);
    response
        .headers_mut()
        .append(header::SET_COOKIE, header_value(cookie));

    Ok(response)
}

fn redirect(location: &str) -> Response {
    Redirect::to(location).into_response()
}

fn redirect_with_cookie(location: &str, cookie: String) -> Response {
    let mut response = redirect(location);
    response
        .headers_mut()
        .append(header::SET_COOKIE, header_value(cookie));
    response
}

fn header_value(value: String) -> HeaderValue {
    HeaderValue::from_str(&value).expect("cookie values are valid header text")
}

fn no_store(mut response: Response) -> Response {
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

async fn security_headers(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();

    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(CONTENT_SECURITY_POLICY),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(
        HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static(PERMISSIONS_POLICY),
    );

    if state.config.base_url.starts_with("https://") {
        headers.insert(
            header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static("max-age=31536000; includeSubDomains"),
        );
    }

    response
}
