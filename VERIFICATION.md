# Verification

What was actually run for the second edition, after the three-pass audit.

## Toolchain

- `rustc 1.99.1 (58cf8f9c3 2026-10-13)`
- `cargo 1.99.1 (5f94df478 2026-08-27)`
- `bun 1.4.4`
- Astro 7.4.13, Starlight 0.43.2

## Reference apps

Single-user (`reference/todo-web/`):

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
9 unit + 7 router + 12 end-to-end = 28 passed
```

Authenticated (`reference/todo-web-auth/`):

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
12 unit + 27 auth/security = 39 passed
```

The auth suite covers signup, duplicate email, weak passwords, login, logout,
login rate limiting, CSRF (missing, invalid, and empty), two-user IDOR,
password reset (success, reuse, expiry, session invalidation), Argon2id
prefix/unique salts, hashed session/reset tokens, SQL injection as plain text,
secure cookies, session rotation, security headers, and escaping. Password
reset uses a recording mailer in tests and the console mailer in development;
release builds do not log the link.

## Book checks

```console
$ bun run check
Astro: 0 errors, 0 warnings, 0 hints
45 pages checked: 0 error(s), 27 warning(s)
99 code block(s) checked: 0 problem(s)
Concept scan (curated terms, every occurrence, no page-wide allowlists) is clean across 9 Part 1 pages

$ bun run stats
45 pages, 29,426 prose words, 0 outside 500–2,000

$ bun run build
46 page(s) built

$ bun run links
All 2,760 internal links resolve.
```

The 27 warnings are advisory style checks: code blocks followed directly by a
heading or another block, and a few long code blocks. They do not fail the
gate. `bun run check` now also runs `stats --strict`.

## Checkpoints

`bun run checkpoints` runs three sequences and proves each new test fails on the
previous checkpoint and passes on its own:

| Sequence | Checkpoints | Prior-step probes |
|---|---|---|
| Single-user app | `00…12` | 01–09 and 11 fail on the previous; 10 is the e2e-harness step |
| First Rust | `f00…f09` | f01–f09 fail on the previous |
| Accounts and security | `a00…a08` | a01–a07 fail on the previous; a08 is the 39-test app |

The probe files keep an unsubstituted `__CRATE__` placeholder; the runner
substitutes the **previous** crate’s library name before compiling. It rejects a
probe that fails on a missing external crate or on a compiler error that is not
a missing API; the previous checkpoints carry the next probe’s test-only
dependencies. The final run:

```console
09: ok — 10 test(s) passed
  new test on 08: failed as expected (runtime assertion failed)
f09: ok — 1 test(s) passed
  new test on f08: failed as expected (missing API (E0425))

a07: ok — 1 test(s) passed
  new test on a06: failed as expected (missing API (E0433))
a08: ok — 39 test(s) passed
  note: a08 is the full authenticated app; no prior-step probe.

All checkpointed behaviors fail on the previous checkpoint and pass on their own.
```

Single-user steps 05–09 and 11 fail on runtime assertions; steps 01–04 and the
foundation/auth sequences fail on the intended missing API.

That is 26 prior-step probes, plus the 28-test single-user app and the 39-test
auth app at their ship checkpoints. The checkpoint crates are small behavior
snapshots, not byte-for-byte historical copies of every file; the final apps
remain the source of truth for quoted code.

## Audit and visual pass

Twelve independent read-only reviews covered audience assumptions, Rust
foundations, app chapters, auth/security, navigation, verification integrity,
code quotes, build/live deployment, prose, public claims, accessibility, and
design. The high-impact findings were fixed:

- missing `serde`, `sqlx`, `thiserror`, `argon2`, `getrandom`, `sha2`, `base64`,
  and `subtle` dependency steps
- auth handlers quoted from the real app, with auth-reference markers
- `#[serde(default)]` on the CSRF field so a missing token is `403`, not `422`
- empty CSRF tokens rejected
- console mailer no longer logs reset links in release builds
- dummy Argon2 verification for unknown emails
- redirect helper removed from the claims because the app has no `next`
- HTTP/HTML/CSS/SQL primer and “New words” tables
- template evolution from list to table, complete web imports, `thiserror`
- stale test counts, environment-variable names, hashes, and links
- code/terminal wrapping on phones, landing path, active sidebar group, search
  status/clear-button accessibility, dark contrast, touch targets

Visual QA with Playwright at 1440×900 and 390×844:

- landing path and first chapters render without page overflow
- mobile code blocks wrap (`pre-wrap`) instead of clipping
- the sidebar opens only the current part and scrolls the active link into view
- signup on the auth app redirects to the signed-in empty list

## Known residual risks

- Signup returns the same `303 /login` for a new and a duplicate email and does
  not create a session. Login success still distinguishes an account, which is
  expected.
- Rate limiting is per-process and keyed by client IP plus email; a multi-process
  deployment needs a shared store.
- CSRF uses signed double-submit bound to the session hash; production must set
  a stable `CSRF_SECRET` and should use `__Host-` cookies where sibling
  subdomains are untrusted.
- HSTS is sent when `BASE_URL` is HTTPS; production must terminate TLS and not
  rely on proxy headers.
- The concept scan is a curated term list. It checks every occurrence in the
  nine Part 1 pages and uses no page-wide allowlists, but it is not a full
  semantic audit of every Rust concept.
- Checkpoint probes are test-first: foundation/auth steps and single-user steps
  01–04 fail because the previous checkpoint lacks the new API, while
  single-user HTTP steps 05–09 and 11 fail on runtime assertions. The runner
  rejects missing external crates and unrelated compiler errors, but it does
  not add stubs that would make every probe assertion-level.
- Not tested: real email delivery, email verification, 2FA, OAuth, roles, or a
  professional security audit.

## Deployment

The second edition is published at
<https://pratirupm.github.io/learn-rust-web/>. The Pages workflow runs both
reference suites, all three checkpoint sequences, book checks, build, and link
checker before deploying.
