---
title: Tests, Result, and errors
description: Check behavior with tests, return failures as values, and give each error a message.
---

A test states what should happen. When the fact is false, the test fails and points at the difference. Tests are how we know a function still behaves after a change.

Not every call can succeed. A title can be empty or too long. Rust does not use exceptions for this; it returns a `Result`: either the value or an error. The caller decides what to do.

We will validate a title, define an error type with `thiserror`, propagate failures with `?`, and test the error cases.

## New words

| Word | Meaning |
| --- | --- |
| Test attribute | `#[test]`, which marks a function as a test. |
| Assertion | A check such as `assert!` or `assert_eq!` that panics when false. |
| Panic | An unrecoverable failure that stops the current thread. |
| `Result<T, E>` | Either `Ok(T)` or `Err(E)`. |
| `Ok` | The success variant of a `Result`. |
| `Err` | The failure variant of a `Result`. |
| `Option<T>` | Either `Some(T)` or `None`; no reason is attached. |
| `?` | Returns early on `Err`, or unwraps `Ok` and continues. |
| `unwrap` | Takes the value out of `Ok` or panics on `Err`. |
| `expect` | Like `unwrap`, with your own panic message. |
| Error type | A type that describes what went wrong. |
| `Display` | The trait that formats an error for people. |
| Dependency | A crate your package uses. |
| `thiserror` | A crate that generates error boilerplate. |

## A test states a fact

A title is valid when it has text after trimming and is no longer than 20 characters. Write the test first:

```rust title="src/main.rs"
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_title_is_rejected() {
        assert_eq!(validate_title("   "), Err(TitleError::Empty));
    }
}
```

`#[cfg(test)]` builds this module only for tests. `use super::*` brings the code above into scope. `assert_eq!` compares the result and panics with both sides when they differ.

Before the check existed, the test failed like this:

```console
$ cargo test
running 1 test
test tests::empty_title_is_rejected ... FAILED

assertion `left == right` failed
  left: Ok("")
 right: Err(Empty)
```

The function returned success for spaces. The test made the missing rule visible before the fix.

## Result says it might fail

```rust title="src/main.rs"
use thiserror::Error;

const MAX_TITLE_LEN: usize = 20;

#[derive(Debug, Error, PartialEq)]
enum TitleError {
    #[error("Task cannot be empty.")]
    Empty,
    #[error("Task is too long (max {0} characters).")]
    TooLong(usize),
}

fn validate_title(raw: &str) -> Result<String, TitleError> {
    let title = raw.trim();

    if title.is_empty() {
        return Err(TitleError::Empty);
    }

    if title.chars().count() > MAX_TITLE_LEN {
        return Err(TitleError::TooLong(MAX_TITLE_LEN));
    }

    Ok(title.to_string())
}
```

`Result<String, TitleError>` means success carries a `String`, failure carries a `TitleError`. The variants are the complete list of failures. `TooLong(usize)` carries the limit so the message can include it. `#[error("...")]` tells `thiserror` how to implement `Display`; `{0}` fills in the first field.

Add the dependency with Cargo:

```console
$ cargo add thiserror
      Adding thiserror v2.0.21 to dependencies
```

`thiserror` is a crate from crates.io, Rust's package registry. Cargo writes it into `[dependencies]` in `Cargo.toml`. The lockfile records the exact version used.

An `Option` says a value may be absent and gives no reason. A `Result` says an operation may fail and names the reason. Finding a task with `find` returns `Option`; validating a title returns `Result`.

## The question mark

The `?` operator keeps the happy path flat. If the value is `Ok`, it unwraps and continues. If it is `Err`, it returns that error from the function.

```rust title="src/main.rs"
fn short_title(raw: &str) -> Result<String, TitleError> {
    let title = validate_title(raw)?;
    let first = title.split_whitespace().next().unwrap_or("");
    Ok(first.to_string())
}
```

`short_title` returns the same error type, so `?` can return early. The last line wraps the success in `Ok`.

`main` can return `Result` too:

```rust title="src/main.rs"
fn main() -> Result<(), TitleError> {
    let title = validate_title("  ship it now  ")?;
    let short = short_title(&title)?;
    println!("{title} ({short})");
    Ok(())
}
```

Run it with a valid title:

```console
$ cargo run
ship it now (ship)
```

If the title were empty, the runtime would print `Error: Empty` and exit with a failure status. The `?` moved the error out of `main` without a `match`.

`unwrap` and `expect` are shortcuts for tests and experiments. They turn `Err` into a panic:

```console
$ cargo run
thread 'main' (...) panicked at src/main.rs:
called `Result::unwrap()` on an `Err` value: Empty
```

A panic stops the thread and prints a message; it is not a value the caller can handle. Use `unwrap` when a failure means a bug, not when input can be bad.

## Test the errors

```rust title="src/main.rs"
    #[test]
    fn title_is_trimmed() {
        assert_eq!(validate_title("  milk  ").unwrap(), "milk");
    }

    #[test]
    fn too_long_title_reports_the_limit() {
        let long = "x".repeat(MAX_TITLE_LEN + 1);
        assert_eq!(
            validate_title(&long),
            Err(TitleError::TooLong(MAX_TITLE_LEN))
        );
    }

    #[test]
    fn the_error_has_a_message() {
        assert_eq!(TitleError::Empty.to_string(), "Task cannot be empty.");
    }

    #[test]
    fn a_valid_title_can_be_shortened() -> Result<(), TitleError> {
        assert_eq!(short_title("  two owls  ")?, "two");
        Ok(())
    }
```

`assert_eq!` works because `TitleError` derives `PartialEq`. Its `Debug` derive prints the variant when the assertion fails. The `Display` test checks the human message. A test function can return `Result`: `Ok(())` passes, and an `Err` fails the test.

```console
$ cargo test
running 5 tests
test tests::a_valid_title_can_be_shortened ... ok
test tests::empty_title_is_rejected ... ok
test tests::the_error_has_a_message ... ok
test tests::title_is_trimmed ... ok
test tests::too_long_title_reports_the_limit ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

All five behaviors pass, including the trim check from the start.

## If something went wrong

**`the ? operator can only be used in a function that returns Result or Option`** (`E0277`): make the function return `Result`, or handle the error with `match`. Calling `?` in a plain `main` is the common case.

**`called Result::unwrap() on an Err value`**: the code assumed success. Move the error handling up with `?`, or use `expect` with a message that explains the assumption.

**`TitleError doesn't implement Display`**: a variant is missing its `#[error("...")]` attribute. `thiserror` uses that message to build `Display`.

**`missing field ...` in an error variant**: the variant carries data, so the constructor needs it, such as `TooLong(MAX_TITLE_LEN)`.

## Going deeper

<details>
<summary>Converting one error into another</summary>

`?` calls `From` to convert the error type when the function returns a different one. A variant marked `#[from]` gets that conversion generated. This lets a function return one app error while calling helpers that return database or IO errors.

</details>

<details>
<summary>When to use a boxed error</summary>

`Box<dyn std::error::Error>` erases the concrete error type. It is handy in small programs and tests that combine several error types. A custom enum is better when callers must tell failures apart. `thiserror` is for libraries; `anyhow` is a popular alternative for applications.

</details>

Tests and `Result` make failure part of the design. Next, collections and iterators put many values to work.

Next: [collections iterators closures](/learn-rust-web/part-1/collections-iterators-closures/).
