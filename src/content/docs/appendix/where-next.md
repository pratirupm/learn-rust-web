---
title: Where next
description: Projects and topics that build on the todo app.
---

You have a working, tested, multi-user web app. The next step depends on what
you want to strengthen.

## Replace the console mailer

The reset link is printed to the console so the flow can be learned and tested
without an email provider. A real deployment needs:

- an email provider with SPF, DKIM, and DMARC
- a delivery adapter implementing the same `Mailer` trait
- bounce and complaint handling
- a queue and retry policy
- logs that never contain the raw token

Do not point the console mailer at production and call it done.

## Verify email addresses

A verification token is the same shape as a reset token: random, hashed at rest,
single-use, expiring. Add `users.email_verified_at`, send a link, and refuse
login until it is set. Then the signup “email already exists” response can stay
generic without blocking real users.

## Add a second factor

TOTP is the smallest useful second factor. Store a secret encrypted at rest,
show a QR code during setup, and require a six-digit code after the password.
Recovery codes are part of the feature, not an afterthought.

OAuth and SSO are a different project; they replace the password step and bring
their own state, redirect, and account-linking risks.

## Add roles or sharing

A personal todo app does not need roles. A shared list does. That means
membership rows, an authorization matrix, invitation tokens, and tests for every
role × resource combination. This is where authorization bugs multiply.

## Deploy the app

A real deployment needs:

- bound to `0.0.0.0` behind a reverse proxy
- TLS termination and HSTS
- a process supervisor
- backups with `VACUUM INTO`
- a shared rate-limit store
- structured logs and request ids
- `cargo audit` in the release routine

The book’s GitHub Pages site hosts the book, not the app.

## Test harder

The next testing tools worth learning:

- `insta` for snapshot tests of rendered HTML
- `proptest` for generated titles, emails, and filters
- `wiremock` or `httpmock` when the app calls another service
- `criterion` for benchmarks, after you have a reason to measure

## Read the source

The Rust Book’s chapters on smart pointers, threads, and async are the natural
sequel. The axum examples repository is the best source for extractor patterns.
The SQLx README explains migrations and compile-time queries. The OWASP Cheat
Sheet Series is the reference for the security topics this book introduces.

The habit that matters is the one you practiced here: write the behavior down,
watch it fail, make it pass, clean up, save the step.
