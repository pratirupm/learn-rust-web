---
title: Rust for programmers
description: Map the ideas you already know onto Rust before the first chapter.
---

You already know how to program. This page is a map, not a lesson. Read it now,
then come back when a Rust word feels familiar but not quite the same.

## The one-sentence version

Rust is a compiled language with strong static types, no garbage collector, and
a compiler that tracks who owns each value.

That last part is the new idea. Everything else has a cousin in a language you
already know.

## The map

| You may know | Rust |
|---|---|
| variables and constants | `let`, `let mut`, `const` |
| functions and methods | `fn`, `impl` blocks |
| a class or record | `struct` |
| an interface or abstract class | `trait` |
| `null` or `nil` | `Option<T>` |
| exceptions | `Result<T, E>` and `?` |
| a package manager | Cargo and `Cargo.toml` |
| modules or namespaces | `mod`, `use`, `pub` |
| a list or dictionary | `Vec<T>`, `HashMap<K, V>` |
| a for-each loop with a lambda | iterators and closures |
| `async`/`await` | futures plus a runtime such as tokio |
| generics | generics, usually inferred |
| a build script | `cargo build`, `cargo run`, `cargo test` |

Rust has no inheritance. It has traits, composition, and enums. If you reach
for a base class, reach for a trait or a struct that contains another struct.

## Ownership in one example

This is the shape that surprises people:

```rust
fn main() {
    let name = String::from("Ada");
    greet(name);
    // greet(name); // error: name was moved
}

fn greet(name: String) {
    println!("Hello, {name}");
}
```

`String` owns heap memory. Passing it to `greet` moves ownership; the caller
cannot use it again. If `greet` only needs to read, it should take `&str`:

```rust
fn main() {
    let name = String::from("Ada");
    greet(&name);
    greet(&name);
}

fn greet(name: &str) {
    println!("Hello, {name}");
}
```

`&name` borrows the text. The caller keeps ownership, and the function promises
not to keep the reference after it returns. That promise is checked at compile
time.

## How to read a signature

```rust
fn validate_title(raw: &str) -> Result<String, String>
```

Read it as: “`validate_title` takes a borrowed string (`&str`) and returns
either an owned `String` or an error message (`Result<String, String>`).”

- `&str` means “I am reading text I do not own.”
- `String` means “I own this text and can keep it.”
- `Result<T, E>` means “success is `T`; failure is `E`.”
- `?` after a call means “if this failed, return the error now.”

## The compiler is part of the lesson

Rust error messages name the value, the line, and often the fix. When the
compiler says a value was moved, it is not being pedantic; it is showing you
where ownership changed. The first part of the book walks through those errors
on purpose.

## What Rust asks you to give up

- no implicit null
- no exceptions
- no inheritance
- no garbage collector
- no “it compiles, so it probably works” for ownership

In exchange you get memory safety without a GC, exhaustive pattern matching,
and a type system that catches whole classes of bugs before the program runs.

## Keep this page nearby

The first chapters define each of these words again with a small example. Use
this page as the big picture, not as a substitute for typing the code.

Next: [HTTP, HTML, and SQL](/learn-rust-web/start/web-primer/).
