---
title: Collections, iterators, and closures
description: Store many tasks in a Vec, count words in a HashMap, and transform lists with iterators.
---

One task is a value. A todo list is many values, and the page needs counts by status and by word. You met `Vec` in Borrowing and references; this chapter uses it in full, adds a key-value map, and introduces iterators that walk both.

A closure is a small function you write where you need it. Iterators and closures fit together: `filter` keeps items, `map` changes them, `count` reduces them, and `collect` builds a new collection.

We will compute todo stats from a list and a map, then look at what the compiler says when a borrow or a move is wrong.

## New words

| Word | Meaning |
| --- | --- |
| Collection | A type that holds several values. |
| `Vec<T>` | A growable list of `T`. |
| Element | One value inside a collection. |
| Index | A position in a list, starting at 0. |
| `HashMap<K, V>` | A map from keys of type `K` to values of type `V`. |
| Key | The lookup value in a map. |
| Entry | A map slot used to insert or update one key. |
| Iterator | A value that produces items one at a time. |
| Closure | An unnamed function written inline, such as `\|task\| task.done`. |
| Capture | A closure taking values from the surrounding scope. |
| Adapter | An iterator method that returns another iterator, such as `map`. |
| Consumer | An iterator method that produces a final value, such as `count`. |
| `collect` | A consumer that builds a collection from an iterator. |

## Vec is a growable list

```rust title="src/main.rs"
fn main() {
    let mut tasks = Vec::new();
    tasks.push(String::from("write tests"));
    tasks.push(String::from("write docs"));

    println!("{} tasks", tasks.len());
    println!("first: {}", tasks[0]);
}
```

`Vec::new()` creates an empty list. `push` adds to the end and may reallocate. `len()` returns a `usize`, and `tasks[0]` reads the first element. Indexing past the end panics; `.get(0)` returns an `Option` instead.

A `Vec<T>` owns its elements. Passing it by value moves the list; passing `&tasks` borrows it; passing `&mut tasks` allows changes such as `push`.

The examples use this task type:

```rust title="src/main.rs"
#[derive(Debug, Clone, PartialEq)]
struct Task {
    title: String,
    done: bool,
}
```

The stats functions take a slice of these tasks.

## HashMap counts by key

```rust title="src/main.rs"
use std::collections::HashMap;

fn word_counts(tasks: &[Task]) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for task in tasks {
        for word in task.title.split_whitespace() {
            *counts.entry(word.to_lowercase()).or_insert(0) += 1;
        }
    }
    counts
}
```

`HashMap<String, usize>` maps each lowercase word to a count. `entry(key)` finds the slot for a key. `or_insert(0)` puts `0` there if it is missing, and returns a mutable reference to the value. The `*` follows that reference so `+= 1` updates the stored number.

HashMap order is not guaranteed. If the page needs a stable order, collect the pairs into a `Vec` and sort them.

## Iterators and closures

An iterator produces items one at a time. The three common ways to start one differ in ownership:

| Call | Yields | Effect |
| --- | --- | --- |
| `tasks.iter()` | `&Task` | borrows each item |
| `tasks.iter_mut()` | `&mut Task` | borrows each item mutably |
| `tasks.into_iter()` | `Task` | consumes the list |

Adapters transform or filter; consumers end the chain:

```rust title="src/main.rs"
fn main() {
    let mut tasks = vec![Task::new("write tests"), Task::new("write docs")];
    tasks[0].finish();

    let done = tasks.iter().filter(|task| task.done).count();
    let titles: Vec<&str> = tasks
        .iter()
        .filter(|task| !task.done)
        .map(|task| task.title.as_str())
        .collect();

    println!("{done} done, open: {titles:?}");
}
```

`filter` keeps items where the closure returns `true`. `map` turns each item into something else. `count` returns a number, and `collect` builds the `Vec`. The type annotation tells `collect` what to build; without it the compiler may ask for help.

A closure is written between pipes: `|task| task.done`. It borrows `tasks` while the iterator runs. A `move` closure takes ownership of what it captures:

```rust title="src/main.rs"
fn labels_with(prefix: String, tasks: &[Task]) -> Vec<String> {
    tasks
        .iter()
        .map(move |task| format!("{prefix} {}", task.title))
        .collect()
}
```

`move` moves `prefix` into the closure, so the closure can outlive the function's stack frame. It still borrows each task for the duration of the call.

Changing every task uses `iter_mut`:

```rust title="src/main.rs"
fn mark_all_done(tasks: &mut [Task]) {
    for task in tasks.iter_mut() {
        task.done = true;
    }
}
```

The `for` loop takes each `&mut Task` in turn. The mutable borrow of the slice lasts for the loop, so the code cannot also read the list inside it.

## Putting it together

```rust title="src/main.rs"
fn completion(tasks: &[Task]) -> String {
    let done = tasks.iter().filter(|task| task.done).count();
    format!("{done}/{} done", tasks.len())
}

fn open_titles(tasks: &[Task]) -> Vec<&str> {
    tasks
        .iter()
        .filter(|task| !task.done)
        .map(|task| task.title.as_str())
        .collect()
}
```

The open list reuses the same chain with a different filter.

Write the test before trusting the count:

```rust title="src/main.rs"
#[test]
fn completion_counts_done_tasks() {
    let tasks = vec![
        Task { title: String::from("write tests"), done: false },
        Task { title: String::from("write docs"), done: true },
    ];
    assert_eq!(completion(&tasks), "1/2 done");
}
```

The final suite also checks open titles, marking, word counts, and the move closure.

An early version counted every task and failed:

```console
$ cargo test
assertion `left == right` failed
  left: "2/2 done"
 right: "1/2 done"
```

The filter was the fix. The finished program prints completion, open titles, word counts, labels, and the count after marking everything done:

```console
$ cargo run
1/2 done
open: ["write tests"]
words: {"tests": 1, "docs": 1, "write": 2}
["task: write tests", "task: write docs"]
2/2 done
```

The map's print order can differ between runs; the values are what matter. The tests pass:

```console
$ cargo test
running 5 tests
test tests::completion_counts_done_tasks ... ok
test tests::open_titles_keeps_order ... ok
test tests::marking_changes_every_task ... ok
test tests::words_are_counted_ignoring_case ... ok
test tests::a_move_closure_owns_its_prefix ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

All five behaviors pass.

## If something went wrong

**`cannot borrow 'tasks' as mutable because it is also borrowed as immutable`** (`E0502`): the code pushes while iterating over `&tasks`. Collect changes first, or use an index and avoid holding a reference across the push.

**`borrow of moved value: 'tasks'`** (`E0382`): a `for task in tasks` loop calls `into_iter` and consumes the list. Use `&tasks` or `tasks.iter()` if the list is needed afterward.

**`borrow of moved value: 'prefix'`** after a `move` closure: the closure took ownership. Clone before the closure if the outer scope still needs the value.

**`type annotations needed`** on `collect` (`E0283`): say what to build, such as `let titles: Vec<&str> = ...`.

## Going deeper

<details>
<summary>Iterators are lazy</summary>

Adapters such as `map` and `filter` do not run until a consumer asks for items. A chain with no consumer does nothing. `collect` or `count` drives the chain, and each item passes through one step at a time. This is why a chain can process a large list without building intermediate vectors.

</details>

<details>
<summary>Other useful consumers</summary>

`sum` adds numeric items, `max` returns the largest as an `Option<T>`, `any` checks whether one item matches, and `find` returns the first match as an `Option`. `fold` carries an accumulator through the whole iterator, which covers many custom reductions.

</details>

Lists and maps hold the data. Next, modules and traits give a growing program structure.

Next: [modules crates traits](/learn-rust-web/part-1/modules-crates-traits/).
