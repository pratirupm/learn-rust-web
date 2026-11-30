---
title: A todo is data
description: Define a Todo, a filter enum, and the counts the page will show.
---

A task in this app has three facts: an id, a title, and whether it is done. The
id lets a form say which task it means. The title is text the user owns. Done is
a yes-or-no flag.

Before the database or the browser, we describe those facts in Rust. A `struct`
groups named fields, and an `enum` names the few states a value can be in. The
tests in this step check the rules that do not need a server: which tasks a
filter keeps, and how many are active or done.

## New words

| Word | Meaning |
|---|---|
| `struct` | a named group of fields |
| field | one named value in a struct |
| method | a function that takes `self` |
| `enum` | a type with a fixed set of variants |
| variant | one possible shape of an enum |
| `derive` | a macro that writes a trait implementation |
| iterator | a lazy sequence of values |
| closure | an inline function such as `|task| task.done` |

## Add the dependencies

The model uses serde for the query string and SQLx for the database row. Add
them now, before the derives appear:

```console
$ cargo add serde --features derive
$ cargo add sqlx --features runtime-tokio,sqlite,macros
$ cargo add tokio --features full
$ cargo add anyhow
$ cargo add --dev tempfile
```

These are the same crates the store chapter uses. Adding them here keeps every
code block in this step compilable.

## The behavior

A filter keeps the right tasks, and the counts agree with the filtered list.

Write the tests first, even though the types do not exist. Add them to
`src/domain.rs`:

<!-- verify: src/domain.rs -->
```rust title="src/domain.rs"
    #[test]
    fn filters_match_the_right_todos() {
        let open = todo(1, "open", false);
        let closed = todo(2, "closed", true);

        assert!(Filter::All.matches(&open));
        assert!(Filter::Active.matches(&open));
        assert!(!Filter::Done.matches(&open));
        assert!(Filter::Done.matches(&closed));
        assert!(!Filter::Active.matches(&closed));
    }
```

<!-- verify: src/domain.rs -->
```rust title="src/domain.rs"
    #[test]
    fn counts_and_filtering_agree() {
        let todos = vec![todo(1, "a", false), todo(2, "b", true), todo(3, "c", false)];

        let counts = counts(&todos);
        assert_eq!(counts.active, 2);
        assert_eq!(counts.done, 1);
        assert_eq!(counts.total, 3);

        let active = apply_filter(todos, Filter::Active);
        assert_eq!(active.len(), 2);
        assert!(active.iter().all(|todo| !todo.done));
    }
```

The test helper `todo` does not exist either. Run `cargo test` and the compiler
starts with the first missing name. That is the shape of the next few edits.

## The types

Add `use serde::Deserialize;` at the top of `src/domain.rs`; the filter will use
it when the query string arrives later. Add the task type above the tests:

<!-- verify: src/domain.rs -->
```rust title="src/domain.rs"
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct Todo {
    pub id: i64,
    pub title: String,
    pub done: bool,
}
```

`id` is `i64`, the integer SQLite uses for a row id. `title` is `String` because
the struct owns the text; a `&str` would borrow from someone else and force a
lifetime everywhere the struct travels. `done` is `bool`.

The `derive` line asks Rust to generate four implementations. `Debug` lets
`{:?}` print the struct in a test failure. `Clone` makes an explicit copy
possible. `PartialEq` lets tests compare values with `assert_eq!`. `sqlx::FromRow`
teaches SQLx how to build a `Todo` from a database row; it arrives properly in
the store step, and does no harm now.

Next, the filter. It has exactly three states, so an enum fits better than a
string:

<!-- verify: src/domain.rs -->
```rust title="src/domain.rs"
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Filter {
    #[default]
    All,
    Active,
    Done,
}
```

`Copy` means passing a `Filter` copies it instead of moving it; the enum is
three small tags, so copying is cheap. `Default` with `#[default]` makes `All`
the value you get when no filter is asked for. `Deserialize` lets serde build a
`Filter` from `all`, `active`, or `done` in a query string; `rename_all` makes
those names lowercase.

The behavior lives in an `impl` block:

<!-- verify: src/domain.rs -->
```rust title="src/domain.rs"
impl Filter {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Active => "active",
            Self::Done => "done",
        }
    }

    pub fn matches(self, todo: &Todo) -> bool {
        match self {
            Self::All => true,
            Self::Active => !todo.done,
            Self::Done => todo.done,
        }
    }
}
```

`as_str` returns the lowercase name used in links. `matches` borrows the todo
(`&Todo`) because it only reads `done`; the caller keeps ownership. `match` on
`self` is exhaustive: add a fourth filter and the compiler refuses to build
until every arm is handled.

## Counts

The page needs three numbers: active, done, and total. Give them a small struct:

<!-- verify: src/domain.rs -->
```rust title="src/domain.rs"
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Counts {
    pub active: usize,
    pub done: usize,
    pub total: usize,
}
```

`usize` is the type `len()` returns. The counts are derived from a slice of
todos, so they cannot disagree with the list by construction:

<!-- verify: src/domain.rs -->
```rust title="src/domain.rs"
pub fn counts(todos: &[Todo]) -> Counts {
    let done = todos.iter().filter(|todo| todo.done).count();
    Counts {
        active: todos.len() - done,
        done,
        total: todos.len(),
    }
}
```

`&[Todo]` is a borrowed view of a list; the function does not take the `Vec` and
does not copy it. `iter()` walks the items by reference. The closure
`|todo| todo.done` is the condition; `filter` keeps the ones where it is true,
and `count()` turns them into a number.

Filtering consumes the list because the handler will not need the unfiltered
version afterwards:

<!-- verify: src/domain.rs -->
```rust title="src/domain.rs"
pub fn apply_filter(todos: Vec<Todo>, filter: Filter) -> Vec<Todo> {
    todos
        .into_iter()
        .filter(|todo| filter.matches(todo))
        .collect()
}
```

`into_iter()` takes ownership and yields `Todo` values. `filter` drops the ones
that do not match, and `collect()` builds a new `Vec`. `Filter` is `Copy`, so the
closure can use `filter` without capturing it by move.

## Make the tests compile

Add the test helper beside the tests:

<!-- verify: src/domain.rs -->
```rust title="src/domain.rs"
    fn todo(id: i64, title: &str, done: bool) -> Todo {
        Todo {
            id,
            title: title.to_string(),
            done,
        }
    }
```

`&str` comes in, `to_string()` makes the owned title the struct needs. Run the
domain tests:

```console
$ cargo test domain::
running 5 tests
test domain::tests::counts_and_filtering_agree ... ok
test domain::tests::empty_title_is_rejected ... ok
test domain::tests::filters_match_the_right_todos ... ok
test domain::tests::title_is_trimmed ... ok
test domain::tests::too_long_title_is_rejected ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.00s
```

The `4 filtered out` are the database tests from later; your count will differ
until you add them.

## If something went wrong

**`cannot find type 'Todo' in this scope`**: the struct is missing or below the
test module. Rust does not care about order for items, but it does care that the
item exists in the module.

**`no method named 'matches' found for enum 'Filter'`**: the `impl Filter` block
is missing, or `matches` is inside the test module.

**`cannot infer type` on `collect()`**: the function's return type is the hint.
`-> Vec<Todo>` tells `collect` what to build.

**`the trait bound 'Todo: FromRow' is not satisfied`**: the `sqlx::FromRow`
derive is missing from the struct.

## Save this step

```console
$ git status
$ git add src/domain.rs
$ git commit -m "Add todo types and filters"
```

The working state is saved.

## Going deeper

<details>
<summary>Why not store the filter as a `String`?</summary>

A string can hold `"active"`, `"Active"`, `"archive"`, or `""`. Every function
that reads it would need to handle all of those, and typos would reach runtime.
An enum makes the valid states a compile-time list. serde rejects anything else
before the handler runs.

</details>

<details>
<summary>Why does `counts` borrow while `apply_filter` owns?</summary>

Counting only reads, so a slice is enough and the caller keeps the list.
Filtering produces a shorter list; owning the input lets `collect` move values
instead of cloning every `Todo`. The handler chooses the call based on what it
needs next.

</details>

The rules are ready. Next, they get a place to live between runs.

Next: [a store you can test](/learn-rust-web/part-2/a-store-you-can-test/).
