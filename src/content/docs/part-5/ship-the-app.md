---
title: Ship the app
description: Run the quality checks, build a release binary, and write the README.
---

A working app on your machine is a good start. A shipped app has a repeatable
build, a test command someone else can run, and a README that says how. This
step is short on new Rust and long on evidence.

The checks are the same ones the book's reference app runs. If they pass here,
you have a project you can hand to another person without a tour.

## New words

| Word | Meaning |
|---|---|
| release profile | the optimized build settings |
| `cargo fmt` | format the code |
| clippy | the Rust linter |
| tag | a named Git commit |
| graceful shutdown | stop accepting work and finish in-flight requests |

## The behavior

Formatting is clean, clippy is quiet with warnings treated as errors, every test
passes, and a release binary starts and answers.

Run the checks from the project folder:

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
```

The first prints nothing when the code is formatted. The second compiles every
target, including tests, and fails on any warning. The third runs the unit,
router, and end-to-end suites.

A healthy run looks like this:

```console
$ cargo test
running 9 tests
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
...
running 12 tests
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
...
running 7 tests
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
```

The exact names and durations differ; the counts should be 9, 12, and 7 for the
reference app. Your project may have a different number if you skipped an
optional test.

## The release build

The debug build is for developing. A release build optimizes the code and is
what you would copy to another machine:

```console
$ cargo build --release
   Compiling todo-web v0.1.0 (...)
    Finished `release` profile [optimized] target(s) in ...
```

Run it with a database path and a port:

```console
$ PORT=3000 DATABASE_PATH=todos.db ./target/release/todo-web
2026-11-29T19:46:31.188874Z  INFO todo_web: listening on http://127.0.0.1:3000
```

Stop it with Ctrl+C. The shutdown future in `main` lets axum stop accepting new
connections before the process exits:

<!-- verify: src/main.rs -->
```rust title="src/main.rs"
    let shutdown = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown)
        .await?;
```

`expect` is acceptable here: if the process cannot install a Ctrl+C handler,
there is no sensible way to keep running. It is a startup invariant, not a
request path.

## The README

A README answers three questions: what is this, how do I run it, and how do I
check it. The reference README is short on purpose:

<!-- verify: README.md -->
```markdown title="README.md"
# todo-web

A server-rendered todo app in Rust, built one test at a time.
```

<!-- no-verify: the README nests a bash fence; this excerpt is flattened -->
```markdown title="README.md"
## Run

    cargo run
    # http://127.0.0.1:3000
```

The project's README also lists `PORT` and `DATABASE_PATH`, the test commands,
and the route table. Copy the shape, not the exact words; your project deserves
its own description.

## A final manual pass

Automated tests do not see layout, color, or focus. Do this once, with a fresh
database:

1. Run `cargo run` and open `http://127.0.0.1:3000`.
2. Add three tasks, including one with a long title.
3. Toggle one, edit another, delete the third.
4. Follow each filter and check the counts.
5. Stop the server, start it again, and confirm the tasks are still there.
6. Repeat the click-through at a phone width, with JavaScript disabled.

If all six pass, the single-user app is done; Part 6 turns it into a multi-user app.

## If something went wrong

**`cargo fmt --check` prints a diff**: run `cargo fmt`, then run the check again.

**clippy fails on a warning**: fix the warning; do not add `#[allow]` without a
reason. The book's code is warning-free on the pinned toolchain.

**The release binary cannot find the database**: it uses the working directory
for `todos.db` unless `DATABASE_PATH` is set. Run it from the folder where you
want the file, or pass an absolute path.

**Port 3000 is busy**: use `PORT=3001` and open the matching URL.

## Save this step

```console
$ git add README.md
$ git commit -m "Document how to run the app"
$ git tag first-release
```

The tag is a name for this state. `git tag` lists it; `git show first-release`
shows the commit. Tags are how you mark a version you might want to return to.

## Going deeper

<details>
<summary>Where would this go in production?</summary>

The app binds `127.0.0.1`, which is reachable only from the same machine. A
deployment would bind `0.0.0.0`, put a reverse proxy in front for TLS, run the
process under a supervisor, and back up the SQLite file. Those are operations
topics, not Rust topics, and they are deliberately outside this book.

</details>

<details>
<summary>What is the next Rust step?</summary>

The single-user app is complete. The next part turns it into a multi-user app:
users and sessions, passwords, cookies, CSRF, and authorization. Keep going in
[Accounts and the schema](/learn-rust-web/part-6/accounts-and-schema/). The Rust skills you built here —
ownership across handlers, typed errors, async tests, and SQL — carry over
directly.

</details>

The single-user app is complete. Next, it grows accounts and security. Later,
the appendices are a reference for the commands, errors, and words you met.

Next: [accounts and the schema](/learn-rust-web/part-6/accounts-and-schema/).
