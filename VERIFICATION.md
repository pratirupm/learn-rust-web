# Verification

What was actually run for the second edition, on 2026-11-30.

## Toolchain

- `rustc 1.99.1 (58cf8f9c2 2026-10-13)`
- `cargo 1.99.1 (5f94df478 2026-08-27)`
- `bun 1.4.4`
- Astro 7.4.13, Starlight 0.43.2

## Reference apps

From `reference/todo-web/` (single-user):

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
9 unit + 7 router + 12 end-to-end = 28 passed
```

From `reference/todo-web-auth/` (accounts and security):

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
11 unit + 19 auth/security = 30 passed
```

The auth suite covers signup, duplicate email, weak passwords, login, logout,
rate limiting, CSRF, two-user IDOR, password reset (success, reuse, expiry,
session invalidation), security headers, and escaping. The password-reset test
reads the link from a recording mailer; production uses the console mailer and
is documented as a development adapter.

## Book checks

```console
$ bun run check
Astro: 0 errors, 0 warnings, 0 hints
43 pages checked: 0 error(s), 17 warning(s)
82 code block(s) checked: 0 problem(s)
Concept order is clean across 29 pages.

$ bun run stats
43 pages, 27,135 prose words, 0 outside 500–2,000

$ bun run build
44 page(s) built

$ bun run links
All 2,532 internal links resolve.
```

The 17 warnings are advisory style checks (a code block followed directly by a
heading or another block, and console blocks without a `$` prompt). They do not
fail the gate. Twelve moved chapter URLs are emitted as redirects to their new
slugs, with the `/learn-rust-web` base preserved.

## Checkpoints

`bun run checkpoints` still covers the twelve single-user app steps:

```console
00: ok — 0 tests
...
12: ok — 28 tests
step 01 on checkpoint 00: failed as expected
...
step 11 on checkpoint 10: failed as expected
```

Those probes prove the test-first progression from the first edition. The new
First Rust chapters are checked by the concept-order script and their standalone
examples; the accounts/security arc is checked by the 30-test auth suite. Per-step
checkpoint snapshots for the nine foundation chapters and eight auth chapters
are the remaining QA task, not a claim made here.

## Visual and interaction pass

Rendered in Playwright at 1440×900 and 390×844:

- landing page: new “Rust from zero” framing and “Rust for programmers” action
- `part-1/ownership-and-moves`: sidebar, table of contents, 13 code blocks
- `part-6/password-reset`: reset flow page
- mobile: no horizontal overflow
- auth app at port 3112: `/signup` has a CSRF field, account creation redirects
  to an empty `/` with the signed-in email in the nav

QA screenshots: `/var/home/pm/Documents/lriod/book-qa/` (`ed2-*.png`,
`auth-*.png`).

## Deployment

The first edition deployed successfully through
`https://pratirupm.github.io/learn-rust-web/` (workflow run `46374911224`:
verify 2m50s, build 16s, deploy 10s). The second edition deployed from `main` in workflow run `46382144627`
(verify, build, deploy all green). The workflow runs both reference suites and
the single-user checkpoints before building.

## What was not tested

- Real email delivery. The reset link is printed to the console.
- Email verification, 2FA, OAuth, roles, or sharing.
- A security audit or penetration test.
- Every page at every viewport.
- A screen-reader walkthrough with real assistive technology.

The app is a learning project with secure defaults and tests for the controls it
claims. It is not a substitute for a production audit.
