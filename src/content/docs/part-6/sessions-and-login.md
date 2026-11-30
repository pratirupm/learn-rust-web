---
title: Sessions and login
description: Keep a browser signed in with opaque, server-side sessions and safe cookies.
---

HTTP forgets. Every request arrives with no memory of the last one. A session is
the small piece of state that lets the server recognize a browser between
requests.

The cookie carries a random token. The database stores only a hash of that
token, plus the user and an expiry. A stolen database does not hand out working
sessions, and a stolen cookie can be revoked by deleting one row.

## New words

| Word | Meaning |
|---|---|
| session | server-side state that represents a signed-in browser |
| cookie | a small value the browser sends back on later requests |
| `HttpOnly` | JavaScript cannot read the cookie |
| `SameSite` | which cross-site requests may send the cookie |
| `Secure` | the cookie is only sent over HTTPS |
| token rotation | replacing the session token when the user signs in |
| session fixation | an attacker planting a session the victim later uses |

## The behavior

A valid login sets a session cookie and redirects. The cookie is `HttpOnly`,
`SameSite=Lax`, and `Secure` in production. Logout invalidates the session.
A protected page redirects an anonymous visitor to `/login`.

Write the tests:

```rust
#[tokio::test]
async fn login_sets_a_hardened_cookie() {
    let app = test_app().await;
    register(&app, "ada@example.com", "correct horse battery staple").await;
    logout(&app).await;

    let response = login(&app, "ada@example.com", "correct horse battery staple").await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);

    let cookie = response.headers()["set-cookie"].to_str().unwrap();
    assert!(cookie.contains("HttpOnly"));
    assert!(cookie.contains("SameSite=Lax"));
}
```

## The sessions table

```sql
CREATE TABLE sessions (
    token_hash TEXT PRIMARY KEY,
    user_id    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    expires_at INTEGER NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE INDEX sessions_user_id ON sessions(user_id);
```

The primary key is the hash, not the raw token. Lookup hashes the incoming
cookie and asks for that key. Expiry is a Unix timestamp; comparing integers is
simple and portable.

## Create a session

<!-- verify: auth:src/db.rs -->
```rust
pub async fn create_session(
    pool: &SqlitePool,
    token_hash: &str,
    user_id: i64,
    expires_at: i64,
    created_at: i64,
) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO sessions (token_hash, user_id, expires_at, created_at) VALUES (?, ?, ?, ?)",
    )
    .bind(token_hash)
    .bind(user_id)
    .bind(expires_at)
    .bind(created_at)
    .execute(pool)
    .await?;

    Ok(())
}
```

`auth::random_token()` asks the operating system for 32 bytes and encodes them
URL-safe. `hash_token` is SHA-256 in hex. The raw token exists only in the
response cookie and the browser.

## The cookie

<!-- verify: auth:src/auth.rs -->
```rust
pub fn session_cookie(token: &str, secure: bool) -> String {
    cookie(SESSION_COOKIE, token, SESSION_TTL_SECONDS, secure)
}
```

`HttpOnly` keeps JavaScript away. `SameSite=Lax` stops most cross-site POSTs
from carrying the cookie. `Secure` is off on local HTTP and on in production.
The production flag is configuration, not a code change.

## Login

<!-- verify: auth:src/web.rs -->
```rust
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
```

The message is identical for an unknown email and a wrong password. The
reference login also runs Argon2 against a fixed dummy hash when the email is
missing, so the two paths do similar work; timing is not perfectly equal, but
the obvious gap is closed. The old
session is deleted before the new one is created, so a pre-login session cannot
survive the privilege change.

The login handler ends by calling one helper that creates the session and sets the cookie:

<!-- verify: auth:src/web.rs -->
```rust title="src/web.rs"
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
```

## Logout

Logout is a POST with CSRF, not a link. It deletes the session row and clears
the cookie. A `GET /logout` link would let another site sign the user out with
an image tag.

## Protecting a page

The `CurrentUser` extractor reads the cookie, hashes it, joins `sessions` and
`users`, and checks the expiry. Every protected handler asks for it. If the
session is missing or expired, the extractor returns `AppError::Unauthorized`,
which redirects to `/login`.

## If something went wrong

**Login succeeds but the next request is anonymous**: the cookie is missing
`Path=/`, or the response did not include the jar. Return `(jar, response)` from
the handler.

**The cookie is not sent over HTTP**: `Secure` is on while running locally. Turn
it on only through `SECURE_COOKIES=true` or an explicit config flag.

**`no such table: sessions`**: the auth database is fresh; run the schema
initialization before the server starts.

**Old sessions still work after logout**: the handler clears the cookie but does
not delete the row. Do both.

## Save this step

```console
$ git add src/auth.rs src/db.rs src/web.rs templates/login.html tests/auth.rs
$ git commit -m "Add sessions and login"
```

## Going deeper

<details>
<summary>Why hash the session token?</summary>

A session token is a bearer credential: whoever has it is the user. If the
database leaks raw tokens, every active session is compromised. Storing only a
hash means a leaked database gives an attacker no usable cookie, the same reason
passwords are hashed.

</details>

Next: [password reset](/learn-rust-web/part-6/password-reset/).
