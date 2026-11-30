---
title: A security review
description: Map threats to controls, run the security tests, and write down what is out of scope.
---

Security is not a feature you finish. It is a set of claims, each backed by a
control and a test. This chapter turns the previous ones into a review you can
run before calling the app done.

It does not make the app audited. It makes the assumptions visible.

## New words

| Word | Meaning |
|---|---|
| threat model | the assets, attackers, and paths you are defending against |
| attack surface | every input and endpoint an attacker can reach |
| defense in depth | more than one control for the same risk |
| least privilege | giving each query or user the minimum access it needs |
| dependency audit | checking libraries for known vulnerabilities |
| PII | personally identifiable information, such as an email address |

## The threat model

| Asset | Threat | Control | Test |
|---|---|---|---|
| Passwords | database leak | Argon2id, no plaintext | hash prefix test |
| Sessions | cookie theft | hashed tokens, `HttpOnly`, rotation | cookie-header test |
| Tasks | IDOR | `user_id` in every query | two-user test |
| Forms | CSRF | signed token bound to the session | missing/forged-token `403` |
| Login | guessing | rate limit, generic errors | five-failure `429` |
| Signup | enumeration | same redirect/status; no session | two-signup response test |
| Reset | account takeover | single-use hashed token, expiry, session deletion | reuse/expiry test |
| Browser | XSS/clickjacking | escaping, CSP, `frame-ancestors` | escaped-title/header test |
| Database | SQL injection | bound values only | quote-in-title test |
| Logs | secret leakage | no passwords/tokens in fields | review |

## The test matrix

Run the whole suite, then read the names. Every row should have a test or a named
manual review whose failure would be obvious:

```console
$ cargo test
running 12 tests
...
running 27 tests
...
```

The exact counts will differ as you add cases. The point is that security tests
live beside behavior tests, not in a document someone forgets.

## Dependencies

```console
$ cargo audit
$ cargo deny check
```

Both tools need to be installed and configured. `cargo audit` checks the
lockfile against the RustSec advisory database. `cargo deny` can also enforce
licenses and duplicate versions. Run them when you update dependencies, not
only at release.

Pin versions in `Cargo.toml`, commit `Cargo.lock`, and read the changelog before
a major upgrade. A dependency is code you ship.

## Secrets and logs

- Read secrets from the environment, never from a committed file.
- `BASE_URL` and `SECURE_COOKIES` are configuration, not secrets.
- If you add a signing key later, keep it out of Git and rotate it.
- Never log passwords, session tokens, reset tokens, or full request bodies in
  production. The development console mailer prints the reset link.
- Log user ids, route names, status codes, and request ids.
- Treat email addresses as PII; do not put them in public dashboards.

## What this app does not defend against

- A compromised host or database
- A malicious browser extension
- Phishing after login
- Email delivery, verification, and password-reset abuse at scale
- 2FA, OAuth, SSO, or account recovery without email
- DDoS and credential stuffing beyond a single-process rate limit
- A determined attacker with a valid session and the user's device

Write these down. “Out of scope” is a security decision, not an omission.

## The review checklist

- [ ] Every mutation is a POST with a CSRF token.
- [ ] Every todo query includes the current user id.
- [ ] A missing row and a foreign row both return `404`.
- [ ] Passwords use Argon2id; no plaintext or fast hash.
- [ ] Session and reset tokens are random and stored hashed.
- [ ] Cookies are `HttpOnly`, `SameSite=Lax`, and `Secure` in production.
- [ ] Login rotates the session; logout and reset delete sessions.
- [ ] Login and reset bodies are generic; login uses a dummy hash on unknown
      emails. Signup status can still reveal an existing email without
      verification; treat that as residual risk.
- [ ] Login, signup, forgot-password, and reset submissions are rate limited
      by client IP; production uses a shared store.
- [ ] All SQL values are bound.
- [ ] Templates escape user text.
- [ ] CSP, `nosniff`, `frame-ancestors`, and `Referrer-Policy` are present.
- [ ] Reset links expire, are single-use, and are never logged in production.
- [ ] `cargo audit` is clean or the remaining advisory is understood.

## If something went wrong

**A test passes but the row is still reachable**: assert the response body and
the database state, not only the status code.

**`cargo audit` reports a transitive crate**: update the parent, or document why
the advisory does not apply. Do not ignore it silently.

**The checklist item is “we will do it later”**: write the test now, even if it
is ignored with a reason. A later without a test becomes a never.

## Save this step

```console
$ git add tests/ SECURITY.md
$ git commit -m "Add the security review"
```

## Going deeper

<details>
<summary>What a real audit adds</summary>

An external audit looks at code you did not write, deployment configuration,
secret management, incident response, and the assumptions the team stopped
noticing. It is not a replacement for tests, and tests are not a replacement for
it. This book gives you the vocabulary to read an audit report and the habits to
make one boring.

</details>

The app is complete: accounts, sessions, reset, ownership, and a security review
with evidence. The appendices are the reference you will come back to.
