---
title: Structs, enums, and match
description: Group facts into a struct, name the states of a value with an enum, and branch exhaustively.
---

A `struct` groups named facts. An `enum` names the few shapes a value can take.
Together they let the type system describe the domain instead of passing loose
strings and numbers around.

We model a task and the three ways to filter a list. The test comes first: an
`Active` filter keeps only open tasks.

## New words

| Word | Meaning |
|---|---|
| `struct` | a named group of fields |
| field | one named value inside a struct |
| `impl` | a block of methods for a type |
| method | a function whose first argument is `self` |
| `enum` | a type with a fixed set of variants |
| variant | one possible shape of an enum |
| `match` | a branch that must cover every variant |
| `Option<T>` | `Some(value)` or `None` |

## The behavior

An `Active` filter keeps tasks whose `done` flag is false. A `Done` filter keeps
the rest. `All` keeps everything.

Write the test:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn task(title: &str, done: bool) -> Task {
        Task {
            title: title.to_string(),
            done,
        }
    }

    #[test]
    fn active_keeps_open_tasks() {
        assert!(Filter::Active.matches(&task("milk", false)));
        assert!(!Filter::Active.matches(&task("milk", true)));
    }
}
```

The test names `Task` and `Filter` before they exist, so the compiler complains.

```console
$ cargo test
error[E0425]: cannot find type `Task` in this scope
 --> src/main.rs:7:41
  |
7 |     fn task(title: &str, done: bool) -> Task {
  |                                         ^^^^ not found in this scope
...
```

The first error names the next thing to write. That is the next edit.

## The struct

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub title: String,
    pub done: bool,
}
```

`String` owns the title. `done` is a boolean. The fields are `pub`, so other
modules can read and set them; without `pub`, they stay private to the module.
The derive line asks the compiler to generate `Debug` (printing in failures),
`Clone` (explicit copies), and `PartialEq` (comparison in tests). The generated
implementations compare every field in order, so tests can compare whole values.

A method reads or changes the value:

```rust
impl Task {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            done: false,
        }
    }

    pub fn finish(&mut self) {
        self.done = true;
    }
}
```

`Self` is the type being implemented. `new` takes a borrowed `&str`, copies it into an owned `String`, and returns a `Task`. It has no `self`, so it is an associated function, called as `Task::new("milk")`. `finish` takes `&mut self`, so it is a method called on a value, and the caller must declare that value `mut`.

Two smaller shapes cover labels and wrappers:

```rust
struct TaskId(u64);
struct Marker;
```

`TaskId(7)` is a tuple struct: its one field is positional. `Marker` is a unit struct: it has no fields and can mark a type without carrying data.

## The enum

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Filter {
    #[default]
    All,
    Active,
    Done,
}
```

`Copy` makes passing a filter cheap. `Default` with `#[default]` makes `All` the
value used when no filter is requested.

The behavior is an `impl` block:

```rust
impl Filter {
    pub fn matches(self, task: &Task) -> bool {
        match self {
            Self::All => true,
            Self::Active => !task.done,
            Self::Done => task.done,
        }
    }
}
```

`match` covers every variant. Add a fourth filter and the compiler refuses to
build until every arm handles it. That is exhaustive matching.

An enum can also carry different data in each variant. `Filter` is a plain
choice; a change to a task needs a payload:

```rust
enum Change {
    Rename(String),
    Finish,
}

fn apply(task: &mut Task, change: Change) {
    match change {
        Change::Rename(title) => task.title = title,
        Change::Finish => task.finish(),
    }
}
```

`Change::Rename` holds a `String`; `Change::Finish` holds nothing. The match
binds the inner title only in the arm that has one. Each variant is a different
shape, but both are `Change`, so one function can accept either.

## match and if let

`match` can return a value:

```rust
let label = match filter {
    Filter::All => "all",
    Filter::Active => "active",
    Filter::Done => "done",
};
```

When only one variant matters, `if let` is shorter:

```rust
if let Some(task) = tasks.first() {
    println!("{}", task.title);
}
```

`Option<T>` is an enum with two variants: `Some(value)` and `None`. There is no
`null`; the type forces you to handle the missing case.

## A test that drives the design

```rust
#[test]
fn each_filter_matches_its_own_tasks() {
    let open = task("a", false);
    let done = task("b", true);

    assert!(Filter::All.matches(&open));
    assert!(Filter::All.matches(&done));
    assert!(Filter::Active.matches(&open));
    assert!(!Filter::Active.matches(&done));
    assert!(Filter::Done.matches(&done));
    assert!(!Filter::Done.matches(&open));
}
```

`matches` takes a task and returns a boolean. The filter is a value, so the
test can use the same rule the app uses without repeating the branches.

## If something went wrong

**`cannot find type 'Task'`**: the struct is below the test module or missing.
Items can be in any order, but they must exist in the module.

**`missing field 'done'`**: every field must be set when a struct is built
without `Default`.

**`non-exhaustive patterns`**: the `match` is missing a variant. Add the arm;
the compiler is listing the shapes you have not handled.

**`cannot borrow as mutable`**: `finish` takes `&mut self`, so the binding must
be `let mut task`.

**`no method named 'finish' found`** (`E0599`): the method is missing from
`impl Task`, or the value is borrowed as `&Task` when the method needs `&mut
self`.

**`cannot move out of ... behind a shared reference`** (`E0507`): a `&Task`
cannot give away its `String`. Clone the title or hand back a `&str`.

## Save this step

```console
$ git add src/main.rs
$ git commit -m "Model tasks and filters"
```

The snapshot now includes the task model.

## Going deeper

<details>
<summary>Structs vs classes</summary>

A struct has no inheritance. Behavior comes from `impl` blocks and traits. If
you would reach for a base class, reach for a trait or put one struct inside
another. Composition is the default.

</details>

Data has a shape. Next, prove the shape with tests and handle failure without
exceptions.

Next: [tests, Result, and errors](/learn-rust-web/part-1/tests-result-errors/).
