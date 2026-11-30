---
title: Modules, crates, and traits
description: Split a project into modules, use published crates, and describe shared behavior with traits.
---

A single file stops being enough when the app grows. Rust splits code into modules, and a package can hold both a library and a binary. The library holds reusable logic; the binary starts the program.

Traits describe behavior that several types can share. A trait is close to an interface in other languages, with one difference: a trait can provide default methods built on the methods an implementor must supply.

We will move code into modules, publish a small trait, and preview the traits the web stack uses later.

## New words

| Word | Meaning |
| --- | --- |
| Module | A named section of code, often in its own file. |
| Crate root | The file where a crate starts: `src/lib.rs` or `src/main.rs`. |
| Library | A crate other code can call; it has no `main`. |
| Binary | A crate with `main` that produces an executable. |
| `pub` | Makes an item visible outside its module. |
| `use` | Brings a path into the current scope. |
| Path | A name such as `crate::text::normalize`. |
| Dependency | A crate your package relies on. |
| crates.io | The public registry where Rust crates are published. |
| Trait | A named set of methods that types can implement. |
| `impl Trait for Type` | The block that supplies a trait's methods for one type. |
| Default method | A trait method with a body that implementors can inherit. |
| Trait bound | A requirement such as `T: Summary`. |
| Trait object | A value such as `Box<dyn Summary>` that holds any implementor. |
| `dyn` | Marks a trait used as a dynamic type. |
| Derive | A macro that generates a trait implementation. |

## A library and a binary

The package has two crate roots:

```text
greeter/
  Cargo.toml
  src/
    lib.rs
    main.rs
    task.rs
    text.rs
```

`src/lib.rs` describes the library's public modules:

```rust title="src/lib.rs"
pub mod task;
pub mod text;
```

`src/text.rs` defines the helper the binary imports:

```rust title="src/text.rs"
pub fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
```

`pub mod task;` includes `src/task.rs` and makes the module visible outside the library. The binary can then use both:

```rust title="src/main.rs"
use greeter::task::{Summary, Task};
use greeter::text::normalize;

fn main() {
    let task = Task::new("  write   docs  ");
    println!("{}", normalize(&task.title));
    println!("{}", task.summary());
}
```

The crate name comes from the package name in `Cargo.toml`. `use` brings names into scope so the rest of the file can write `Task` instead of the full path. If `text` were declared with `mod text;` instead of `pub mod text;`, the binary would get:

```console
$ cargo check
error[E0603]: module `text` is private
 --> src/main.rs:2:14
  |
2 | use greeter::text::normalize;
  |              ^^^^ private module
  |
note: the module `text` is defined here
 --> src/lib.rs:2:1
```

A private module is visible inside its own crate, not to the binary. Adding `pub` to the module and to `normalize` fixes it.

## Traits describe behavior

```rust title="src/task.rs"
pub trait Summary {
    fn name(&self) -> &str;

    fn summary(&self) -> String {
        format!("Task: {}", self.name())
    }
}

impl Summary for Task {
    fn name(&self) -> &str {
        &self.title
    }
}
```

`Summary` requires one method, `name`, and provides `summary` as a default. Any type that implements `Summary` gets `summary` for free but can override it.

A trait bound accepts any type that implements the trait:

```rust title="src/task.rs"
pub fn first_summary<T: Summary>(items: &[T]) -> Option<String> {
    items.first().map(|item| item.summary())
}
```

`T: Summary` is the requirement. The function can call `.summary()` because every `T` promises it. Passing a `String` fails with `the trait bound String: Summary is not satisfied` (`E0277`).

A trait object stores different implementors behind one type:

```rust title="src/task.rs"
pub fn all_summaries(items: &[Box<dyn Summary>]) -> Vec<String> {
    items.iter().map(|item| item.summary()).collect()
}
```

`Box<dyn Summary>` means "a box holding some type that implements `Summary`". The box is a pointer, so the compiler knows its size even though the concrete type can differ. Calls go through the box at runtime. This is useful for a list of mixed types; a generic bound is better when every item has the same type.

`#[derive(Debug, Clone, PartialEq)]` is another way to get an implementation. The derive macro writes the `impl` for you. It works for traits the standard library knows how to generate, such as `Debug` and `Clone`; a custom trait needs a hand-written `impl`.

Missing a required method produces `E0046: not all trait items implemented, missing: 'name'`. Calling a trait method without importing the trait produces `E0599` and a help line naming the missing `use`.

## Dependencies from crates.io

A dependency goes in `Cargo.toml`:

```toml title="Cargo.toml"
[dependencies]
thiserror = "2.0.21"
```

Running `cargo add thiserror` writes that line and chooses a version. `crates.io` is the public registry; Cargo downloads the source, builds it, and records the exact version in `Cargo.lock`. A dependency is another crate, not a copy of code into your project.

Version numbers follow semantic versioning: `2.0.21` means the API is compatible within the major version 2. Cargo may pick a newer patch or minor release that still fits.

## Traits in the web stack

The app later uses libraries whose APIs are traits. Askama's `Template` trait renders a page:

```rust
use askama::Template;

fn render<T: Template>(page: &T) -> Result<String, askama::Error> {
    page.render()
}
```

The `#[derive(Template)]` macro implements `Template` for a page struct, as `#[derive(Debug)]` implements `Debug`. The bound says any page type works.

Axum's `IntoResponse` trait turns a value into an HTTP response, and `FromRequestParts` extracts data from a request:

```rust
use axum::response::{IntoResponse, Response};

fn finish<T: IntoResponse>(value: T) -> Response {
    value.into_response()
}
```

These are ordinary traits. The web pages supply the types and bounds; the pattern is the same one used by `Summary`.

## If something went wrong

**`module is private`** (`E0603`): add `pub` to the module declaration, and `pub` to the item the other crate calls.

**`not all trait items implemented`** (`E0046`): the `impl` block is missing a required method. Add it, or give the trait a default body if every implementor can share one.

**`the trait bound ... is not satisfied`** (`E0277`): the type does not implement the trait the function requires. Implement it, or pass a type that already does.

**`no method named ... found`** (`E0599`): the trait is implemented but not imported. Add `use crate::task::Summary;` or the matching path.

## Going deeper

<details>
<summary>Static and dynamic dispatch</summary>

A generic bound such as `T: Summary` is resolved at compile time: the compiler generates a version of the function for each concrete type. A `dyn Summary` is resolved at runtime through a pointer. Generics are usually faster; trait objects keep the binary smaller and allow mixed collections. Both are ordinary tools, not an either-or rule.

</details>

<details>
<summary>The orphan rule</summary>

You can implement a trait for a type only if the trait or the type is local to your crate. This stops two libraries from adding conflicting implementations for a type they do not own. It is why a newtype wrapper sometimes appears around a foreign type.

</details>

Modules keep the code organized, and traits name the behavior. Next, async lets the program wait without blocking a thread.

Next: [async without magic](/learn-rust-web/part-1/async-without-magic/).
