---
title: Password reset
description: Send a single-use reset link, print it to the console in development, and rotate the password safely.
---

People forget passwords. A reset flow is the part of auth that most often leaks
accounts, because it turns an email address into a credential. We build the
safe shape: a random, single-use link that expires, a generic response, and a
console mailer for development.

The link is printed, not emailed. That is a development adapter. The security
review chapter lists real email delivery as out of scope.

## New words

| Word | Meaning |
|---|---|
| reset token | a random secret that authorizes one password change |
| single-use | the token stops working after the first successful reset |
| expiry | the time after which the token is rejected |
| enumeration | learning which email addresses have accounts |
| mailer | the piece of code that delivers a message |
| development adapter | a stand-in that prints instead of sending |

## The behavior

A known email creates one hashed reset token and a link. An unknown email
returns the same page and creates nothing. A valid token changes the password,
deletes the token, and signs out every session. Reuse and expiry fail.

## The table

```sql
CREATE TABLE password_reset_tokens (
    token_hash TEXT PRIMARY KEY,
    user_id    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    expires_at INTEGER NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE INDEX password_reset_tokens_user_id
    ON password_reset_tokens(user_id);
```

Only the hash is stored. The raw token exists in the URL and nowhere else.

## The mailer seam

```rust
pub trait Mailer: Send + Sync {
    fn send_password_reset(&self, to: &str, link: &str) -> anyhow::Result<()>;
}

pub struct ConsoleMailer;

impl Mailer for ConsoleMailer {
    fn send_password_reset(&self, to: &str, link: &str) -> anyhow::Result<()> {
        if cfg!(debug_assertions) {
            tracing::info!(to, link, "password reset link (development)");
        } else {
            tracing::warn!(to, "console mailer is development-only");
        }
        Ok(())
    }
}
```

`AppState` holds `Arc<dyn Mailer>`. The app uses `ConsoleMailer`; tests inject a
recording mailer and read the exact link. A real deployment would implement the
same trait with an email provider.

## Request a reset

<!-- verify: auth:src/web.rs -->
```rust
async fn forgot(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<ForgotForm>,
) -> Result<Response, AppError> {
    auth::check_csrf(&headers, &form.csrf)?;
    let ForgotForm { csrf, email } = form;

    let key = email.trim().to_lowercase();
    if state.limiter.is_limited(&key) {
        return Err(AppError::RateLimited);
    }
    state.limiter.record(&key);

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
```

The body and status do not depend on whether the user exists. The known-email
path does more work to create and deliver the token, so timing can still differ;
production should queue delivery if that matters. The token is deleted before the new one is created, so normally only the newest
link works. Two concurrent requests can interleave; production wraps the
delete-and-create in one transaction or adds a unique user constraint.

`config.base_url` comes from configuration, not the request's `Host` header. A
forged `Host` would otherwise put an attacker's domain in the email.

The generic handler delegates the token and link to one helper:

<!-- verify: auth:src/web.rs -->
```rust title="src/web.rs"
async fn send_reset_link(state: &AppState, user_id: i64, email: &str) -> Result<(), AppError> {
    db::delete_password_resets(&state.pool, user_id).await?;

    let token = auth::random_token();
    let now = auth::now_unix();
    db::create_password_reset(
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
```

## Reset

`GET /reset-password/{token}` hashes the token, looks it up, checks the expiry,
and renders a form. `POST` repeats the check, validates the new password,
updates `users.password_hash`, deletes the token, and deletes every session for
that user.

Deleting the sessions matters. If an attacker stole a session, a password change
must not leave that session alive.

## Security rules

- Always the same response for known and unknown emails.
- Tokens are random, hashed at rest, single-use, and expire on a short timer.
- The reset page sends `Cache-Control: no-store` and `Referrer-Policy:
  no-referrer`.
- Rate limit reset requests by email. Add an IP or gateway limit in production;
  the app is single-process and keys by email.
- CSRF token on the request and reset forms.
- Never log the raw token in production. The console mailer is development-only.
- After a reset, delete all sessions.
- Do not put the token in a query string; keep it in the path.

## Tests

```rust
#[tokio::test]
async fn reset_changes_the_password_and_kills_sessions() {
    let app = test_app_with_mailer().await;
    signup(&app, "ada@example.com", "correct horse battery staple").await;

    forgot(&app, "ada@example.com").await;
    let link = app.mailer.last_link();
    let token = link.rsplit('/').next().unwrap();
    let csrf = reset_form_csrf(&app, token).await;

    let response = reset(&app, token, &csrf, "a much better passphrase").await;
    assert_eq!(response.status(), StatusCode::SEE_OTHER);

    assert!(login(&app, "ada@example.com", "correct horse battery staple")
        .await
        .status()
        .is_client_error());
    assert!(login(&app, "ada@example.com", "a much better passphrase")
        .await
        .status()
        .is_redirection());
}
```

Also test reuse, expiry, unknown email, weak password, missing CSRF, and too
many requests. Each one is a small contract.

## If something went wrong

**Reset link says invalid**: the token was hashed differently on write and read,
or the row expired. Hash the raw token the same way in both places.

**The link points at the wrong host**: the code used the request `Host` header.
Use `BASE_URL` from config.

**The old password still works**: the update targeted the wrong user, or the
handler re-rendered instead of returning after the update.

**The token works twice**: the row is not deleted or marked used. Delete it in
the same transaction as the password update.

## Save this step

```console
$ git add src/mailer.rs src/db.rs src/web.rs templates/forgot.html templates/reset.html tests/auth.rs
$ git commit -m "Add password reset"
```

## Going deeper

<details>
<summary>Email verification uses the same shape</summary>

A verification token is another random secret with an expiry and a single use.
The difference is the action: verification flips an `email_verified_at` column
instead of changing a password. The same hashing, generic response, and rate
limit rules apply.

</details>

Passwords can be recovered. Next, every task gets an owner.

Next: [your todos](/learn-rust-web/part-6/your-todos/).
