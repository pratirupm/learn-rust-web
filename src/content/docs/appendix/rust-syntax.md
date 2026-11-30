---
title: Rust syntax cheat sheet
description: The shapes you will type most often, with a one-line explanation each.
---

Use this page when you remember the idea but not the punctuation.

## A program

```rust
fn main() {
    let name = "Ada";
    println!("Hello, {name}");
}
```

`fn` starts a function. `main` is the entry point. `let` creates a binding.
`println!` is a macro; the `!` is part of its name.

## Variables and types

```rust
let count = 3;          // i32 by default
let mut total = 0;      // mutable
let name: String = String::from("Ada");
let quiet = true;       // bool
let letter = 'a';       // char
```

`mut` allows reassignment. Shadowing is a new `let` with the same name:

```rust
let spaces = "   ";
let spaces = spaces.len();
```

## Functions

```rust
fn add(left: i64, right: i64) -> i64 {
    left + right
}
```

The last expression is the return value. A semicolon turns it into a statement
and discards the value.

## Conditions

```rust
if total > 10 {
    println!("big");
} else {
    println!("small");
}

let label = if quiet { "quiet" } else { "loud" };
```

`if` is an expression, so it can produce a value when both branches have the
same type.

## Loops

```rust
for item in &items {
    println!("{item}");
}

while total < 10 {
    total += 1;
}

loop {
    break;
}
```

## Structs

```rust
struct Task {
    title: String,
    done: bool,
}

impl Task {
    fn new(title: &str) -> Self {
        Self { title: title.to_string(), done: false }
    }

    fn finish(&mut self) {
        self.done = true;
    }
}
```

`Self` is the type being implemented. `&mut self` means the method may change
the value.

## Enums and match

```rust
enum Filter {
    All,
    Active,
    Done,
}

let label = match filter {
    Filter::All => "all",
    Filter::Active => "active",
    Filter::Done => "done",
};
```

`match` must cover every variant. `if let` handles one variant when the rest do
not matter.

## Option and Result

```rust
let found: Option<Task> = tasks.iter().find(|task| !task.done).cloned();
let title = found.map(|task| task.title);

let parsed: Result<i64, _> = "42".parse::<i64>();
let number = parsed?;
```

`Option<T>` is `Some(value)` or `None`. `Result<T, E>` is `Ok(value)` or
`Err(error)`. `?` returns early on `Err` and converts the error through `From`.

## Collections

```rust
let mut items: Vec<String> = Vec::new();
items.push("milk".to_string());

let mut scores: HashMap<String, i64> = HashMap::new();
scores.insert("ada".to_string(), 10);
```

Use `Vec` for an ordered list and `HashMap` for lookup by key.

## Iterators and closures

```rust
let open: Vec<&Task> = tasks.iter().filter(|task| !task.done).collect();
let titles: Vec<&str> = tasks.iter().map(|task| task.title.as_str()).collect();
let done = tasks.iter().filter(|task| task.done).count();
```

A closure is the `|task| ...` part. `collect` needs a target type, usually on
the left of the `let`.

## Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_titles_are_rejected() {
        assert_eq!(validate_title("   ").unwrap_err(), "Task cannot be empty.");
    }
}
```

Tests live beside the code and run with `cargo test`.

## Modules and crates

```rust
pub mod domain;
use crate::domain::Task;

let pool = sqlx::SqlitePool::connect("sqlite:todos.db").await?;
```

`mod` declares a file-backed module. `use` brings a name into scope. A crate is
a package Cargo builds; a dependency is another crate listed in `Cargo.toml`.

## Commands

```console
$ cargo new todo-web --vcs none
$ cargo add axum
$ cargo test
$ cargo run
$ cargo fmt
$ cargo clippy --all-targets -- -D warnings
```
