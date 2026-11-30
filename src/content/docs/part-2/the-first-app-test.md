---
title: The first app test
description: Create the real project and make the first title rule pass.
---

Now we build the real project. In First Rust we used scratch programs to learn
the language. This time the code stays, grows into a web app, and gets tests
that run for the rest of the book.

The first behavior is small: a task title must not be empty. We write the test
before the function exists, watch the compiler complain, and add the smallest
code that makes it pass. That loop is the engine of every step that follows.

Rust can feel strict at first. Tests and compiler messages turn that strictness
into directions: something is wrong, here is where, here is what to change.

## New words

| Word | Meaning |
|---|---|
| test | a function that states a fact and fails when it is false |
| package | a Cargo project described by `Cargo.toml` |
| compiler error | a message that stops the build before tests run |
| `Result` | `Ok(value)` or `Err(error)` |
| `trim` | remove whitespace from both ends of text |

## Make a home for the app

Move to the folder you made in the setup page. Create a Cargo project named
`todo-web`:

```console
$ cargo new todo-web --vcs none
    Creating binary (application) `todo-web` package
note: see more `Cargo.toml` keys and their definitions at https://doc.rust-lang.org/cargo/reference/manifest.html
```

`cargo` is Rust's build tool. `--vcs none` tells Cargo not to create a Git
repository for us. We will make one ourselves, after the first working state.

Move in and look around:

```console
$ cd todo-web
$ ls
Cargo.toml  src
```

Cargo made a binary package. Later the app will have a library part too, so the
tests can call the router without starting a process. Add that shape now. Create
`src/lib.rs` and `src/domain.rs`.

`src/lib.rs` is the library entry point:

<!-- verify: src/lib.rs -->
```rust title="src/lib.rs"
pub mod domain;
```

`pub mod domain;` tells Rust to include `src/domain.rs` and make it visible to
other crates. For now `domain` will hold the rules about a task title.

## The first behavior

The app must not accept an empty task. A title is valid when it has text after
trimming spaces from both ends.

Write that behavior as a test in `src/domain.rs`:

<!-- no-verify: the test module is this small only at the start -->
```rust title="src/domain.rs"
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_is_trimmed() {
        assert_eq!(validate_title("  buy milk  ").unwrap(), "buy milk");
    }
}
```

Read it from the outside in. `#[cfg(test)]` tells Rust to build this module only
when we run tests. `mod tests` puts the tests in their own named box. `use
super::*` brings the code above into the test, so it can call a private function.

`#[test]` marks a function as a test. `assert_eq!` checks that two values are
equal; if they differ, it panics with both values side by side. `.unwrap()`
takes the `Ok` value out of a `Result` and panics on `Err`; in a test, a panic is
a failure.

The test says: a function named `validate_title` exists, and it trims the text.
That function does not exist yet. Run the test anyway:

```console
$ cargo test
   Compiling todo-web v0.1.0 (...)
warning: unused import: `super::*`
 --> src/domain.rs:3:9
  |
3 |     use super::*;
  |         ^^^^^^^^
  |
  = note: `#[warn(unused_imports)]` (part of `#[warn(unused)]`) on by default

error[E0425]: cannot find function `validate_title` in this scope
 --> src/domain.rs:7:20
  |
7 |         assert_eq!(validate_title("  buy milk  ").unwrap(), "buy milk");
  |                    ^^^^^^^^^^^^^^ not found in this scope

For more information about this error, try `rustc --explain E0425`.
warning: `todo-web` (lib test) generated 1 warning
error: could not compile `todo-web` (lib test) due to 1 previous error; 1 warning emitted
```

This is a compile error, not a failing test. Rust refused to build the test
program because one name does not resolve. That is still a useful failure: it
tells us the next small step is to create `validate_title`.

The code `E0425` is the compiler's label for "cannot find this name". The
carets point at the exact text it could not resolve. The warning about
`super::*` is noise; it disappears once the test can see something.

## Make it pass

Add the function above the test module. Start with the smallest version that
satisfies the first test:

```rust
pub fn validate_title(raw: &str) -> Result<String, String> {
    let title = raw.trim();
    Ok(title.to_string())
}
```

`fn` starts a function. `raw: &str` is a borrowed piece of text; the function
reads it but does not take ownership. The arrow says the function returns
`Result<String, String>`: either a trimmed `String`, or an error message as a
`String`.

`trim()` removes whitespace from both ends and returns a `&str` view into the
original text. `to_string()` makes an owned copy, because the returned value must
not borrow from the caller's text.

Run the test:

```console
$ cargo test
   Compiling todo-web v0.1.0 (...)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.14s
     Running unittests src/lib.rs (target/debug/deps/todo_web-...)

running 1 test
test domain::tests::title_is_trimmed ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The test passes. We wrote a behavior down, watched it fail, and changed the
smallest thing that made it true.

## A second behavior

Trimming is not enough. A title of spaces trims to an empty string, and the app
should reject it. Add the test:

<!-- verify: src/domain.rs -->
```rust title="src/domain.rs"
    #[test]
    fn empty_title_is_rejected() {
        assert_eq!(validate_title("   ").unwrap_err(), "Task cannot be empty.");
    }
```

Run the tests:

```console
$ cargo test
running 2 tests
test domain::tests::empty_title_is_rejected ... FAILED
test domain::tests::title_is_trimmed ... ok

failures:

---- domain::tests::empty_title_is_rejected stdout ----

thread 'domain::tests::empty_title_is_rejected' (...) panicked at src/domain.rs:17:42:
called `Result::unwrap_err()` on an `Ok` value: ""
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The test compiled and ran. It expected an error and got `Ok("")`. Add the empty
check after `trim()`:

```rust
    if title.is_empty() {
        return Err("Task cannot be empty.".to_string());
    }
```

Run the tests again. Both pass. The function now has two behaviors and two
tests.

## A limit

Titles can grow without bound. The app should stop at 200 characters. Add a
constant and a test:

<!-- verify: src/domain.rs -->
```rust title="src/domain.rs"
pub const MAX_TITLE_LEN: usize = 200;
```

<!-- verify: src/domain.rs -->
```rust title="src/domain.rs"
    #[test]
    fn too_long_title_is_rejected() {
        let long = "x".repeat(MAX_TITLE_LEN + 1);
        assert!(validate_title(&long).unwrap_err().contains("too long"));
    }
```

Run the test suite. The new test fails because the function still returns `Ok`
for a long string:

```console
$ cargo test
running 3 tests
test domain::tests::empty_title_is_rejected ... ok
test domain::tests::title_is_trimmed ... ok
test domain::tests::too_long_title_is_rejected ... FAILED

thread 'domain::tests::too_long_title_is_rejected' (...) panicked at src/domain.rs:30:39:
called `Result::unwrap_err()` on an `Ok` value: "xxxxxxxx..."
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

Now add the length check. The finished function is:

<!-- verify: src/domain.rs -->
```rust title="src/domain.rs"
pub fn validate_title(raw: &str) -> Result<String, String> {
    let title = raw.trim();

    if title.is_empty() {
        return Err("Task cannot be empty.".to_string());
    }

    if title.chars().count() > MAX_TITLE_LEN {
        return Err(format!(
            "Task is too long (max {MAX_TITLE_LEN} characters)."
        ));
    }

    Ok(title.to_string())
}
```

`chars().count()` counts characters, not bytes. A title with accented letters or
emoji has more bytes than characters, and the limit is about what a person sees.
`format!` builds a new `String` with the limit filled in.

Run the tests:

```console
$ cargo test
running 3 tests
test domain::tests::empty_title_is_rejected ... ok
test domain::tests::title_is_trimmed ... ok
test domain::tests::too_long_title_is_rejected ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Three behaviors, three tests, one small function.

## If something went wrong

**`error[E0425]: cannot find function 'validate_title'`**: the function is
missing, spelled differently, or inside `mod tests`. It must sit above the test
module, at file scope.

**`called 'Result::unwrap_err()' on an 'Ok' value`**: the function returned
success where the test expected an error. That is the test doing its job. Check
the condition that should reject the input.

**`warning: unused import: 'super::*'`**: ignore it while the module has no
callable items. It disappears when the first function lands.

**`error: could not find Cargo.toml`**: you are outside the project. Run `cd
todo-web` and try again.

## Save this step

Initialize Git in the project folder and commit the first working state:

```console
$ git init
Initialized empty Git repository in .../todo-web/.git/
$ git add Cargo.toml Cargo.lock src/lib.rs src/domain.rs
$ git commit -m "Validate todo titles"
[main (root-commit) ...] Validate todo titles
 4 files changed, ...
```

Your hash will differ. That is expected; Git hashes depend on content and time.

## Going deeper

<details>
<summary>Why return `Result<String, String>` instead of a custom error?</summary>

A custom error type is worth its weight when many callers need to tell failures
apart. Right now there is one caller and two messages for a person to read. A
`String` keeps the step small. Later, when database and template errors join the
same handler, the book introduces a typed error and a `From` conversion.

</details>

The title rules are in place. Next, the app needs something to put a title on.

Next: [a todo is data](/learn-rust-web/part-2/a-todo-is-data/).
