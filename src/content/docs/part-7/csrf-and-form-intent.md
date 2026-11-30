---
title: CSRF and form intent
description: Make every POST prove it came from a page the server rendered.
---

A cookie is sent automatically. That convenience is also a vulnerability: a
malicious site can make the browser send a POST to your app with the user's
session cookie attached. If the server only checks the cookie, the attacker can
delete tasks or change a password without ever seeing the response.

CSRF protection adds a second proof: a random token that only a page rendered by
this server knows.

## New words

| Word | Meaning |
|---|---|
| CSRF | cross-site request forgery: another site makes the browser send a request |
| synchronizer token | a secret stored server-side and echoed in the form |
| double-submit cookie | the token is in a cookie and a form field; the server compares them |
| constant-time compare | comparison time does not depend on where the values differ |
| `SameSite` | a cookie rule that limits cross-site sending |

## The behavior

A POST without a valid CSRF token is rejected with `403` before validation or
mutation. The session extractor and the form parser may already have run. A POST with the token from the rendered form succeeds.

Write the test:

```rust
#[tokio::test]
async fn post_without_csrf_is_forbidden() {
    let app = test_app().await;
    let user = signup_and_login(&app, "ada@example.com").await;

    let response = user
        .post("/todos")
        .form(&[("title", "no token")])
        .send()
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}
```

The test sends a valid session cookie and no token. The cookie alone must not be
enough.

## The token

On the first page render, the server creates a random token, stores it in an
`HttpOnly`, `SameSite=Lax` cookie, and puts the same value in a hidden form
field:

```html
<input type="hidden" name="csrf" value="{{ csrf }}">
```

The browser sends both on POST. The token is signed with HMAC-SHA256, and the
signature covers the current session token hash. The server verifies the
signature and then compares the two values in constant time:

<!-- verify: auth:src/auth.rs -->
```rust
pub fn check_csrf(headers: &HeaderMap, secret: &str, submitted: &str) -> Result<(), AppError> {
    let cookie = cookie_value(headers, CSRF_COOKIE).ok_or(AppError::Csrf)?;
    let context = csrf_context(headers);

    if !valid_csrf(secret, &context, &cookie) || !valid_csrf(secret, &context, submitted) {
        return Err(AppError::Csrf);
    }

    if constant_time_eq(&cookie, submitted) {
        Ok(())
    } else {
        Err(AppError::Csrf)
    }
}
```

:::caution
The signature is only as strong as `CSRF_SECRET`. Keep it out of Git, give it a
stable value in production, and rotate it deliberately. Use `__Host-` cookie
names when the deployment has untrusted sibling subdomains.
:::

`constant_time_eq` wraps `subtle`'s `ct_eq`; `is_token` rejects malformed values. A normal `==` returns early on the first
different byte and can leak information through timing. For a short random
token the risk is small, but constant-time comparison is the correct habit.

## Every form

The hidden field goes in the add form, the toggle form, the delete form, the edit
form, login, signup, forgot-password, reset, and logout. A form without it is a
bug.

The request struct carries it:

<!-- verify: auth:src/web.rs -->
```rust
#[derive(Debug, Deserialize)]
struct TodoForm {
    #[serde(default)]
    csrf: String,
    title: String,
}
```

The `#[serde(default)]` matters: without it, a missing token is rejected by
the `Form` extractor as `422` before the handler can return `403`. With the
default, the empty string reaches `check_csrf` and the handler decides.

Validate the token before validation, rate limits, or mutation. The session
extractor may already have looked up the session. A forged
request should not reach any of those.

## Why `SameSite` is not enough

`SameSite=Lax` blocks most cross-site POSTs, but browser behavior varies, older
clients exist, and a same-site subdomain can still be a threat. The token is the
primary control; `SameSite` is defense in depth.

## Login CSRF

Login needs a token too. Without one, an attacker can log a victim into the
attacker's account and observe what the victim does next. The same hidden field
and cookie check apply to `/login` and `/signup`.

## If something went wrong

**Every POST returns `403`**: the cookie is not being set on GET, or the form
field name does not match the struct field.

**The token changes on every request**: `auth::csrf_token` generates a new value even when one exists. Reuse the cookie value.

**The token works in one browser but not another**: the cookie is `Secure` and
the second browser is on plain HTTP. Gate `Secure` on production.

**A form works without the hidden field**: the handler is not checking. Add the
check before the handler body.

## Save this step

```console
$ git add src/auth.rs src/web.rs templates/ tests/auth.rs
$ git commit -m "Require CSRF tokens on every form"
```

## Going deeper

<details>
<summary>Synchronizer tokens vs double-submit</summary>

A synchronizer token lives in the session row and is looked up on POST. A
double-submit token lives in a cookie and a form field. The book uses
double-submit because it also protects the login form before a session exists.
Both are stronger with `SameSite`, HTTPS, and a strict CSP.

</details>

Forms now prove their intent. Next, the browser edge gets locked down.

Next: [hardening the browser edge](/learn-rust-web/part-7/hardening-the-browser-edge/).
