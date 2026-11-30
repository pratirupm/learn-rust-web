---
title: What you will build
description: A server-rendered todo app with forms, filters, SQLite, and tests.
---

The app is a private todo list that runs in the browser and keeps its data in
SQLite. You sign up, log in, and add a task with a form. The server validates
it, stores it, and redirects back to your list. You can tick a task done, edit
its title, filter the list, and delete it. Another account cannot see or change
your tasks.

The first half of the book builds the single-user version. The last two parts
add accounts, sessions, password reset, CSRF, per-user authorization, and
security headers, with tests for each one.

There is no JavaScript. Every button is a form submission, every successful
change ends in a redirect, and every page is rendered on the server. That makes
the browser simple and the server honest: the state lives in one place.

![The finished app on a desktop browser](/learn-rust-web/images/todo-desktop.png)

On a narrow screen the same page reflows without horizontal scrolling. The
table gets tight, but the controls remain usable and the task text wraps.

![The finished app at a phone width](/learn-rust-web/images/todo-mobile.png)

## Accounts and security

The last two parts add signup, login, password reset, and per-user tasks. The
signup page asks for an email and a password; the password is hashed before it
touches the database.

![The signup page](/learn-rust-web/images/auth-signup.png)

The reset link is printed to the console in development, so the flow can be
tested without an email provider. Everything else — sessions, CSRF, ownership,
security headers — is enforced by the server and covered by tests.

## The routes

| Method | Path | What happens |
|---|---|---|
| GET | `/signup` | Create an account |
| GET | `/login` | Sign in |
| POST | `/logout` | Delete the session and return to login |
| GET/POST | `/forgot-password` | Request a reset link (printed in development) |
| GET/POST | `/reset-password/{token}` | Set a new password with a single-use link |
| GET | `/` | Your tasks; `?filter=all\|active\|done` narrows the list |
| POST | `/todos` | Validate and create; redirect on success, `422` on bad input |
| POST | `/todos/{id}/toggle` | Flip done; redirect, or `404` if the id is missing |
| POST | `/todos/{id}/delete` | Delete; redirect, or `404` |
| GET | `/todos/{id}/edit` | Show the edit form, or `404` |
| POST | `/todos/{id}` | Update the title; redirect, `422`, or `404` |
| GET | `/health` | Answer `ok` so a test can prove the server is alive |

## The stack

| Concern | Choice |
|---|---|
| HTTP | axum 0.8 |
| Async runtime | tokio |
| HTML templates | Askama 0.16 |
| Database | SQLite through SQLx 0.9 |
| Styling | Pico CSS v2, classless, from a CDN |
| Errors | thiserror and a custom `IntoResponse` |
| Passwords | Argon2id |
| Sessions | opaque tokens stored hashed in SQLite |
| Security | CSRF, CSP, rate limits, security headers |
| Tests | unit, router, HTTP end-to-end, and security tests |

Every dependency is introduced in the step that needs it. The book never asks
you to add a crate before its test exists.

## What “finished” means

The final app has a test for each route, a test that proves user text is
escaped, a test that restarts the server and checks the data survived, a test
that sends twenty writes at the same time, and tests that prove one user cannot
touch another user's tasks, reuse a reset link, or post a form without a CSRF
token. The last page runs those tests and the quality checks in front of you.

Next: [how this book works](/learn-rust-web/start/how-this-book-works/).
