---
title: Where next
description: Projects and topics that build on the todo app.
---

You have a working server-rendered app with tests. The next step depends on what
you want to strengthen.

## Add users

The largest missing piece is identity. Add a `users` table, a signup form, a
login form, and a session cookie. That forces you to learn:

- password hashing with `argon2`
- `Set-Cookie` and `HttpOnly`
- middleware and request extensions
- CSRF tokens on every POST
- authorization checks in every query

This is a full book on its own. Do not bolt it onto the todo app in one evening
and call it secure; sessions and CSRF have sharp edges.

## Add a JSON API

The same handlers can return JSON with `axum::Json`. Add a token check and a
versioned prefix such as `/api/v1`. Compare how much of the validation and
database code is shared with the HTML routes.

## Add JavaScript, carefully

The app works without JavaScript. If you want partial updates, add HTMX or a
small `fetch` script as an enhancement, not a requirement. Keep every flow
working with JavaScript disabled; the baseline is the feature.

## Learn async internals

The book uses futures without explaining how they are polled. Read about
`Future`, `Pin`, and `Waker` when you need to write a custom future or debug a
stuck task. For application code, tokio's task model is usually enough.

## Test harder

The next testing tools worth learning:

- `insta` for snapshot tests of rendered HTML
- `proptest` for generated titles and filters
- `wiremock` or `httpmock` when the app calls another service
- `criterion` for benchmarks, after you have a reason to measure

## Deploy it

A real deployment adds:

- binding `0.0.0.0` behind a reverse proxy
- TLS termination
- a process supervisor
- database backups with `VACUUM INTO`
- structured logs and a health check

The app's `/health` route is already the contract those tools expect.

## Read the source

The Rust Book's chapters on smart pointers, threads, and async are the natural
sequel. The axum examples repository is the best source for extractor patterns.
The SQLx README explains the difference between runtime and compile-time
queries.

The habit that matters is the one you practiced here: write the behavior down,
watch it fail, make it pass, clean up, save the step.
