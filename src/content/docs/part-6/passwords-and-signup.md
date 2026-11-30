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

A valid signup hashes the password and redirects to `/login` without creating a
session. A password under twelve characters is rejected with a `422`, and the
user row is not created. A duplicate email gets the same redirect as a new one;
the user signs in explicitly.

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

<!-- verify: auth:src/auth.rs -->
```rust
pub fn validate_password(password: &str) -> Result<(), String> {
    let length = password.chars().count();

    if length < MIN_PASSWORD_LEN {
        return Err(format!(
            "Password must be at least {MIN_PASSWORD_LEN} characters."
        ));
    }

    if length > MAX_PASSWORD_LEN {
        return Err(format!(
            "Password must be at most {MAX_PASSWORD_LEN} characters."
        ));
    }

    Ok(())
}
```

No composition rules: no forced uppercase, digit, or symbol. They push people
toward predictable patterns. Length plus a rate limit is a better trade.

## Hash and verify

<!-- verify: auth:src/auth.rs -->
```rust
pub async fn hash_password(password: String) -> anyhow::Result<String> {
    tokio::task::spawn_blocking(move || {
        let mut salt_bytes = [0u8; 16];
        getrandom::fill(&mut salt_bytes).expect("the operating system supplies randomness");
        let salt = SaltString::encode_b64(&salt_bytes)
            .map_err(|error| anyhow::anyhow!("failed to encode password salt: {error}"))?;

        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|hash| hash.to_string())
            .map_err(|error| anyhow::anyhow!("failed to hash password: {error}"))
    })
    .await?
}

pub async fn verify_password(password: String, password_hash: String) -> bool {
    tokio::task::spawn_blocking(move || {
        let Ok(parsed) = PasswordHash::new(&password_hash) else {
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

`getrandom::fill` supplies the salt bytes, and `SaltString::encode_b64` turns
them into the PHC salt. The PHC string contains the salt and parameters, so
there is no separate salt column. Argon2id
is the default in the crate, and its cost parameters are stored with the hash so
future upgrades can rehash on login.

`spawn_blocking` moves the CPU-heavy hashing off the async worker threads. The
function still `.await`s, but the runtime is free to serve other requests while
the hash runs.

Verification returns a `bool` because a failed password is an expected outcome,
not an internal error. The login handler turns `false` into the same message for
every account.

## The signup handler

<!-- verify: auth:src/web.rs -->
```rust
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
```

`is_unique_violation()` is a SQLx helper for the database's duplicate-key error.
The response is the same whether the email was taken or the insert failed for a
reason we do not want to expose.

The duplicate-key check is one small helper:

<!-- verify: auth:src/web.rs -->
```rust
fn is_unique_violation(error: &sqlx::Error) -> bool {
    matches!(error, sqlx::Error::Database(error) if error.is_unique_violation())
}
```

## Do not log secrets

Never put the password, the hash, or the session token in a log line. If a
request fails, log the user id and a short error code, not the form body. A
stolen log should not become a stolen account.

## If something went wrong

**`the trait 'PasswordHasher' is not implemented`**: import
`argon2::password_hash::PasswordHasher`; traits must be in scope for their
methods.

**`SaltString::encode_b64` rejects the salt bytes**: pass a 16-byte array; the
reference uses `getrandom::fill` to create it.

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
