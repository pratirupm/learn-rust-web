---
title: What you will build
description: A server-rendered todo app with forms, filters, SQLite, and tests.
---

The app is a todo list that runs in the browser and keeps its data in SQLite.
You add a task with a form. The server validates it, stores it, and redirects
back to the list. You can tick a task done, edit its title, filter the list, and
delete it.

There is no JavaScript. Every button is a form submission, every successful
change ends in a redirect, and every page is rendered on the server. That makes
the browser simple and the server honest: the state lives in one place.

![The finished app on a desktop browser](/learn-rust-web/images/todo-desktop.png)

On a narrow screen the same page reflows without horizontal scrolling. The
table gets tight, but the controls remain usable and the task text wraps.

![The finished app at a phone width](/learn-rust-web/images/todo-mobile.png)

## The routes

| Method | Path | What happens |
|---|---|---|
| GET | `/` | List tasks; `?filter=all\|active\|done` narrows the list |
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
| Tests | unit tests, router tests, and HTTP end-to-end tests |

Every dependency is introduced in the step that needs it. The book never asks
you to add a crate before its test exists.

## What “finished” means

The final app has a test for each route, a test that proves user text is
escaped, a test that restarts the server and checks the data survived, and a
test that sends twenty writes at the same time. The last page runs those tests
and the quality checks in front of you.

Next: [how this book works](/learn-rust-web/start/how-this-book-works/).
