---
title: Passwords and signup
description: Hash passwords with Argon2id, validate them, and finish the signup flow.
---

A password is a secret the user gives you and expects you to keep. The safe
default is to store a slow, salted hash, never the password itself. Rust has a
well-tested implementation of Argon2id, so we use it instead of inventing a
scheme.

This step adds the password rules, the hash, and the signup handler. The test
comes first: a password shorter than twelve characters is rejected before any
row is written.

## New words

| Word | Meaning |
|---|---|
| hash function | a one-way function that turns data into a fixed-size fingerprint |
| salt | random data added to a password before hashing, so equal passwords differ |
| Argon2id | a deliberate, memory-hard password hashing algorithm |
| PHC string | the text format that stores the algorithm, salt, and hash together |
| verification | checking a password against a stored hash |
| generic error | a message that does not reveal whether an account exists |

## The behavior

A valid signup hashes the password and redirects. A password under twelve
characters is rejected with a `422`, and the user row is not created.

Write the tests:

```rust
#[test]
fn short_passwords_are_rejected() {
    let error = validate_password("short").unwrap_err();
    assert!(error.contains("at least 12"));
}

#[tokio::test]
async fn signup_hashes_the_password() {
    let app = test_app().await;
    let response = signup(&app, "ada@example.com", "correct horse battery staple").await;

    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    let user = db::user_by_email(&app.pool, "ada@example.com")
        .await
        .unwrap()
        .unwrap();
    assert!(user.password_hash.starts_with("$argon2"));
}
```

## The rules

Length is the rule that matters most. A long passphrase has more entropy than a
short string with a symbol and a digit. We ask for at least 12 characters and
cap at 128 so a huge body cannot make hashing expensive on purpose.

```rust
pub fn validate_password(password: &str) -> Result<(), String> {
    if password.chars().count() < 12 {
        return Err("Use at least 12 characters.".to_string());
    }
    if password.chars().count() > 128 {
        return Err("Use at most 128 characters.".to_string());
    }
    Ok(())
}
```

No composition rules: no forced uppercase, digit, or symbol. They push people
toward predictable patterns. Length plus a rate limit is a better trade.

## Hash and verify

```rust
use argon2::Argon2;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng};

pub async fn hash_password(password: String) -> anyhow::Result<String> {
    tokio::task::spawn_blocking(move || {
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|hash| hash.to_string())
            .map_err(|error| anyhow::anyhow!("failed to hash password: {error}"))
    })
    .await?
}

pub async fn verify_password(password: String, stored: String) -> bool {
    tokio::task::spawn_blocking(move || {
        let Ok(parsed) = PasswordHash::new(&stored) else {
            return false;
        };
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    })
    .await
    .unwrap_or(false)
}
```

`SaltString::generate` uses the operating system's random source. The PHC string
contains the salt and parameters, so there is no separate salt column. Argon2id
is the default in the crate, and its cost parameters are stored with the hash so
future upgrades can rehash on login.

`spawn_blocking` moves the CPU-heavy hashing off the async worker threads. The
function still `.await`s, but the runtime is free to serve other requests while
the hash runs.

Verification returns a `bool` because a failed password is an expected outcome,
not an internal error. The login handler turns `false` into the same message for
every account.

## The signup handler

```rust
async fn signup(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<SignupForm>,
) -> Result<Response, AppError> {
    check_csrf(&headers, &form.csrf)?;
    let Some(email) = normalize_email(&form.email) else {
        return signup_error(&state, &form.email, &form.csrf, INVALID_EMAIL_MESSAGE).await;
    };
    if let Err(message) = validate_password(&form.password) {
        return signup_error(&state, &form.email, &form.csrf, &message).await;
    }

    let hash = hash_password(form.password).await?;
    let user_id = match db::create_user(&state.pool, &email, &hash, now_unix()).await {
        Ok(id) => id,
        Err(sqlx::Error::Database(error)) if error.is_unique_violation() => {
            return render_signup(&state, &jar, "Could not create that account.", 422).await;
        }
        Err(error) => return Err(error.into()),
    };

    let token = db::create_session(&state.pool, user_id).await?;
    Ok((jar.add(session_cookie(&state.config, token)), Redirect::to("/")).into_response())
}
```

`is_unique_violation()` is a SQLx helper for the database's duplicate-key error.
The response is the same whether the email was taken or the insert failed for a
reason we do not want to expose.

## Do not log secrets

Never put the password, the hash, or the session token in a log line. If a
request fails, log the user id and a short error code, not the form body. A
stolen log should not become a stolen account.

## If something went wrong

**`the trait 'PasswordHasher' is not implemented`**: import
`argon2::password_hash::PasswordHasher`; traits must be in scope for their
methods.

**`SaltString::generate` needs an RNG**: enable the `rand_core` feature on
`password-hash`, or pass bytes from `getrandom` to `SaltString::encode_b64`.

**`error: expected String, found &str`**: `hash_password` takes `&str` and
returns `String`. Bind the owned value, or borrow it.

**Signup succeeds with a duplicate email**: the unique constraint is missing, or
the handler ignores the database error. Check the schema and the match arm.

## Save this step

```console
$ git add Cargo.toml src/auth.rs src/web.rs src/error.rs tests/auth.rs
$ git commit -m "Hash passwords and add signup"
```

## Going deeper

<details>
<summary>Why not SHA-256?</summary>

SHA-256 is fast. Fast is exactly what an attacker wants when guessing passwords.
Argon2id is deliberately slow and memory-hungry, and its parameters can be tuned
as hardware improves. The stored PHC string records the parameters so old hashes
still verify.

</details>

Passwords are stored safely. Next, the app needs to remember that a browser is
signed in.

Next: [sessions and login](/learn-rust-web/part-6/sessions-and-login/).
