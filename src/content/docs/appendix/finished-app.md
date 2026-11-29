---
title: The finished app
description: The file map, the routes, and the tests that prove the final state.
---

The book's reference app lives in `reference/todo-web/` beside this site. It is
not part of the reader's path or the published site; it is the source the code
quotes are checked against.

## Files

```text
todo-web/
├── Cargo.toml
├── src/
│   ├── main.rs        process startup and graceful shutdown
│   ├── lib.rs         module list and the app export
│   ├── domain.rs      Todo, Filter, counts, title rules
│   ├── db.rs          pool, schema, CRUD queries
│   ├── error.rs       AppError and IntoResponse
│   └── web.rs         state, router, handlers, page structs
├── templates/
│   ├── base.html
│   ├── index.html
│   └── edit.html
└── tests/
    ├── router.rs      in-process HTTP tests
    └── e2e.rs         real-socket end-to-end tests
```

The route table is the quick reference.

## Routes

| Method | Path | Handler |
|---|---|---|
| GET | `/` | `index` |
| POST | `/todos` | `create` |
| POST | `/todos/{id}/toggle` | `toggle` |
| POST | `/todos/{id}/delete` | `delete` |
| GET | `/todos/{id}/edit` | `edit_form` |
| POST | `/todos/{id}` | `update` |
| GET | `/health` | `health` |
| any | unmatched | `not_found` |

## Test counts

| Suite | Tests | What it covers |
|---|---:|---|
| `src/domain.rs` | 5 | title rules, filters, counts |
| `src/db.rs` | 4 | create, list, toggle, update, delete, reopen |
| `tests/router.rs` | 7 | in-process HTTP, validation, 404/405 |
| `tests/e2e.rs` | 12 | real socket, redirects, escaping, restart, concurrency |

The last run reported 9 unit tests, 7 router tests, and 12 end-to-end tests. The
unit count is 5 domain plus 4 database.

## Compare your work

Run the same commands in your project:

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
```

If your test names differ but the behaviors are covered, that is fine. The
book's file names are a guide; the contracts are the point.

## Known limits

- One user, no accounts or sessions
- No CSRF tokens, because there is no login state to protect
- The filter is not preserved across a mutation
- No pagination; the list renders every row
- No JavaScript, by design

These are choices for a first web app, not accidents. The “Where next” page
lists the paths out.
