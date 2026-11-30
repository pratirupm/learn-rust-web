---
title: Hardening the browser edge
description: Add security headers, a strict CSP, rate limits, and safe redirects.
---

Authentication and authorization protect the data. The browser edge protects
the person using it. Headers tell the browser what the page may load, rate
limits slow guessing, and a checked redirect stops a login page from becoming an
open door to another site.

None of these replace the earlier controls. They are layers.

## New words

| Word | Meaning |
|---|---|
| CSP | Content Security Policy: rules for what a page may load or run |
| HSTS | tells browsers to use HTTPS for this site, never plain HTTP |
| rate limit | a cap on attempts in a time window |
| open redirect | a `next` URL that sends the user to an attacker's site |
| clickjacking | embedding the app in another page to trick clicks |
| MIME sniffing | a browser guessing a file type instead of trusting the header |

## The behavior

Every response carries a strict set of headers. A login with the wrong password
is limited after five attempts in fifteen minutes. A `next` parameter only
accepts a local path. The page loads no third-party assets.

Write the tests:

```rust
#[tokio::test]
async fn security_headers_are_present() {
    let app = test_app().await;
    let response = app.get("/login").await;

    let csp = response.headers()["content-security-policy"].to_str().unwrap();
    assert!(csp.contains("default-src 'self'"));
    assert!(csp.contains("frame-ancestors 'none'"));
    assert_eq!(response.headers()["x-content-type-options"], "nosniff");
}
```

The test reads the response, not the source. Headers added in a layer are small
to lose during a cleanup; the test keeps them.

## Self-host the stylesheet

A CSP that allows a CDN is weaker than one that allows only this origin. Pico is
one small CSS file, so vendor it:

<!-- verify: auth:src/web.rs -->
```rust
const CONTENT_SECURITY_POLICY: &str = "default-src 'self'; style-src 'self'; img-src 'self' data:; form-action 'self'; frame-ancestors 'none'; base-uri 'none'";
const PERMISSIONS_POLICY: &str = "camera=(), microphone=(), geolocation=()";

...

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
```

`default-src 'self'` blocks external scripts, styles, fonts, and frames. `form-
action 'self'` keeps forms on this origin. The template links
`/static/pico.min.css`, and the reader copies the Pico file plus its license
into `static/`.

Serve the vendored file from the router, and enable the filesystem feature:

```console
$ cargo add tower-http --features trace,fs
```

<!-- verify: auth:src/web.rs -->
```rust title="src/web.rs"
.nest_service("/static", ServeDir::new(STATIC_DIR))
```

The app has no inline scripts or styles, so the policy does not need
`'unsafe-inline'`. That is a design decision paying off.

## The other headers

```text
X-Content-Type-Options: nosniff
X-Frame-Options: DENY
Referrer-Policy: no-referrer
Permissions-Policy: camera=(), microphone=(), geolocation=()
```

`nosniff` stops a browser from treating a text file as JavaScript.
`X-Frame-Options` stops clickjacking; `frame-ancestors` in the CSP does the same
for modern browsers. `Referrer-Policy` keeps reset tokens out of the `Referer`
header when a user follows an external link. `Permissions-Policy` turns off
features the app does not use.

HSTS is sent when `BASE_URL` starts with `https://`. Production must terminate
TLS; browsers ignore HSTS received over plain HTTP, and the app does not infer
the scheme from proxy headers.

## Rate limits

```rust
pub struct RateLimiter {
    attempts: Mutex<HashMap<String, Vec<Instant>>>,
}

impl RateLimiter {
    pub fn is_limited(&self, key: &str) -> bool {
        let mut attempts = self.attempts.lock().unwrap();
        let window_start = Instant::now() - Duration::from_secs(15 * 60);
        let recent = attempts.entry(key.to_string()).or_default();
        recent.retain(|at| *at > window_start);
        recent.len() >= 5
    }

    pub fn record(&self, key: &str) {
        let mut attempts = self.attempts.lock().unwrap();
        attempts.entry(key.to_string()).or_default().push(Instant::now());
    }
}
```

This is per process and resets on restart. It is enough to slow a single-node
learning app. A real deployment uses a shared store such as Redis or a gateway
rule; say that out loud in the code review.

Apply the limiter to login and forgot-password. Key login by normalized email;
key reset by email and optionally IP.

## Redirects

This app does not accept a `next` parameter. Login always goes to `/`; logout
goes to `/login`. That removes the open-redirect class entirely.

If you add a `next` parameter later, validate it against a fixed origin, not
with a `starts_with('/')` check. `//evil.example` and `/\evil.example` are
treated as another host by browsers. A URL parser plus an origin comparison is
the safe shape.

## Session and cookie review

- `HttpOnly`, `SameSite=Lax`, `Secure` in production
- new session on login, old session deleted
- logout deletes the row
- reset deletes every session
- expiry checked on every request
- CSRF token on every POST

## If something went wrong

**The page has no styling after the CSP**: the stylesheet is still loaded from
the CDN. Move it under `/static` and check the path.

**The CSP blocks fonts**: self-host the font, or add its origin to `font-src`.
Do not add `'unsafe-inline'` to make a warning disappear.

**Rate limiting blocks the tests**: each test app needs a fresh limiter, and
tests should not share a key.

**A new `next` parameter redirects to another site**: validate it against the
app's origin with a URL parser; do not trust a leading slash alone.

## Save this step

```console
$ git add src/rate_limit.rs src/main.rs src/web.rs static/ tests/auth.rs
$ git commit -m "Add security headers and rate limits"
```

## Going deeper

<details>
<summary>Why CSP is not a substitute for escaping</summary>

A CSP limits damage when an injection slips through, but it does not make unsafe
HTML safe. Askama still escapes every value. The layers are complementary:
escaping prevents the injection; CSP limits what an injected page can load.

</details>

The controls are in place. Next, prove they hold together.

Next: [a security review](/learn-rust-web/part-7/a-security-review/).
