---
title: Borrowing and references
description: Let functions read and change values without taking ownership, and learn the one-writer rule.
---

Passing every `String` into a function would be awkward. The caller would lose the value, or clone it at every call. References solve that: a function can look at a value, or change it in place, while the owner keeps it.

A reference is a pointer with rules. The rules stop pointers into moved data and stop two writers from changing the same value. Rust checks them at compile time.

We will write functions that read text, add to a list, and summarize a list. Then we will break the rules and read the errors.

## New words

| Word | Meaning |
| --- | --- |
| Reference | A value that points at another value: `&T` or `&mut T`. |
| Borrow | Creating a reference; the owner keeps ownership. |
| Immutable borrow | A `&T` reference that can only read. |
| Mutable borrow | A `&mut T` reference that can read and change. |
| Aliasing | More than one way to reach the same value. |
| `Vec<T>` | A growable list of `T`. This chapter uses one; Collections covers it in full. |
| `vec![...]` | Builds a `Vec` from a list of values. |
| Slice | A borrowed view of a contiguous part of a collection. |
| `&str` | A borrowed view of UTF-8 text. |
| `&[T]` | A borrowed view of a sequence of `T`. |
| Lifetime | How long a reference stays valid. |
| NLL | A borrow ends at its last use, not at the end of the block. |
| Reallocation | Moving a growable collection to a larger heap block. |

## Peek without taking

```rust title="src/main.rs"
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_word_stops_at_the_space() {
        assert_eq!(first_word("two owls"), "two");
    }
}
```

Run it before the function exists.

```console
$ cargo test
warning: unused import: `super::*`
error[E0425]: cannot find function `first_word` in this scope
 --> src/main.rs:9:20
  |
9 |         assert_eq!(first_word("two owls"), "two");
  |                    ^^^^^^^^^^ not found in this scope
...
error: could not compile `borrow` (bin "borrow" test) due to 1 previous error
```

Add the function:

```rust title="src/main.rs"
fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}
```

`text: &str` is borrowed. The returned `&str` points into the same text; no characters are copied. The result is valid as long as the input is valid, so the caller must keep the original alive. `unwrap_or("")` handles empty input without panicking.

## Change through a mutable reference

`&mut T` gives a function permission to change a value. The caller needs a mutable binding and must pass `&mut`:

```rust title="src/main.rs"
fn add_task(tasks: &mut Vec<String>, title: &str) {
    tasks.push(title.trim().to_string());
}
```

`Vec<T>` is a growable list of values, and `vec![...]` builds one from a list. `&mut Vec<String>` borrows the list mutably because `push` may grow it. `title` stays `&str` because the function only reads it. `to_string()` creates the owned `String` the list stores.

```rust title="src/main.rs"
    #[test]
    fn adding_a_task_changes_the_list() {
        let mut tasks = Vec::new();
        add_task(&mut tasks, "  write tests  ");
        assert_eq!(tasks, vec![String::from("write tests")]);
    }
```

The test binding is `mut`, and the call passes `&mut tasks`. After the call, the borrow ends and the list can be compared. The caller kept ownership throughout.

## One writer or many readers

At any moment, a value can have either one mutable reference or many shared references, but not both. Two mutable references would allow racing writers. A shared reference beside a mutable one could read data while it changes or moves.

```rust title="src/main.rs"
fn main() {
    let mut title = String::from("Two Owls");
    let first = &mut title;
    let second = &mut title;
    first.push('!');
    second.push('?');
    println!("{first} {second}");
}
```

Compile it and the second borrow is rejected.

```console
$ cargo check
error[E0499]: cannot borrow `title` as mutable more than once at a time
 --> src/main.rs:4:18
  |
3 |     let first = &mut title;
  |                 ---------- first mutable borrow occurs here
4 |     let second = &mut title;
  |                  ^^^^^^^^^^ second mutable borrow occurs here
5 |     first.push('!');
  |     ----- first borrow later used here
```

A shared reference beside a mutation is also rejected:

```rust title="src/main.rs"
fn main() {
    let mut tasks = vec![String::from("write")];
    let first = &tasks[0];
    tasks.push(String::from("test"));
    println!("{first}");
}
```

This version is rejected for the same reason.

```console
$ cargo check
error[E0502]: cannot borrow `tasks` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:5
  |
3 |     let first = &tasks[0];
  |                  ----- immutable borrow occurs here
4 |     tasks.push(String::from("test"));
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
5 |     println!("{first}");
  |                ----- immutable borrow later used here
```

`push` can reallocate and move the elements, leaving `first` pointing at the old block. Use the reference before the mutation, or copy the value out:

```rust
let first = tasks[0].clone();
tasks.push(String::from("test"));
println!("{first}");
```

A clone costs something, but the cost is visible.

## Slices are borrowed windows

A slice is a reference to a run of elements. `&[T]` is a slice of `T`, and `&str` is a slice of UTF-8 bytes. Both carry a pointer and a length, and neither owns the data.

```rust title="src/main.rs"
fn summarize(tasks: &[String]) -> String {
    let first = if tasks.is_empty() {
        "none"
    } else {
        tasks[0].as_str()
    };
    format!("{} tasks, first: {first}", tasks.len())
}
```

A borrowed `Vec<String>` can be passed where `&[String]` is expected because Rust views the vector as a slice. Add the test:

```rust title="src/main.rs"
    #[test]
    fn summarize_borrows_without_taking() {
        let tasks = vec![String::from("a"), String::from("b")];
        assert_eq!(summarize(&tasks), "2 tasks, first: a");
        assert_eq!(tasks.len(), 2);
    }
```

The second assertion proves the list is still usable. `&tasks[1..]` borrows everything from index 1 onward. Range bounds are checked at runtime; an out-of-bounds range panics.

## Borrows end at the last use

Modern Rust uses non-lexical lifetimes: the compiler tracks the last use of a reference, and the borrow ends there.

```rust title="src/main.rs"
fn main() {
    let mut tasks = vec![String::from("write")];
    let first = &tasks[0];
    println!("{first}");
    tasks.push(String::from("test"));
    println!("{} tasks", tasks.len());
}
```

Run it and the borrow ends before the push.

```console
$ cargo run
write
2 tasks
```

`first` is not used after the first `println!`, so the shared borrow ends before `push` needs a mutable one. Reordering those lines brings the error back.

The full example adds `add_task` and `summarize` around the same list:

```rust title="src/main.rs"
fn main() {
    let mut tasks = vec![String::from("write"), String::from("test")];
    add_task(&mut tasks, "  ship  ");
    println!("{}", summarize(&tasks));
    println!("first word: {}", first_word("two owls"));
}
```

The output shows the added task and the borrowed first word.

```console
$ cargo run
3 tasks, first: write
first word: two
```

The tests check the same three behaviors.

```console
$ cargo test
running 3 tests
test tests::adding_a_task_changes_the_list ... ok
test tests::first_word_stops_at_the_space ... ok
test tests::summarize_borrows_without_taking ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

All three behaviors hold.

## If something went wrong

**`cannot borrow ... as mutable more than once`** (`E0499`): two mutable borrows overlap. Finish the first before creating the second.

**`cannot borrow ... as mutable because it is also borrowed as immutable`** (`E0502`): a shared reference is alive at a mutation. Use it first, clone it, or restructure the work.

**`cannot borrow ... as mutable, as it is not declared as mutable`** (`E0596`): add `mut` to the binding.

**`missing lifetime specifier`** (`E0106`): a function returns a reference, but the compiler cannot tell which input it comes from. With one input, elision handles it. With two, write `fn pick<'a>(first: &'a str, second: &'a str) -> &'a str`.

## Going deeper

<details>
<summary>What does `'a` mean?</summary>

A lifetime parameter names a region during which a reference is valid. `fn pick<'a>(first: &'a str, second: &'a str) -> &'a str` says the result may point into either input, so both must live at least as long as the result. The compiler checks the relationship without runtime bookkeeping. Elision covers most functions.

</details>

<details>
<summary>When the rule must run at runtime</summary>

`RefCell<T>` moves the one-writer rule to runtime and panics if it is broken. It is useful for graphs and interior mutability where the compiler cannot see the borrows. Compile-time checking remains the default because a compile error is better than a panic.

</details>

References let functions read and change without taking ownership. Next, grouping data gives those values a shape.

Next: [structs enums and match](/learn-rust-web/part-1/structs-enums-and-match/).
