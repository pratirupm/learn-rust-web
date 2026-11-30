---
title: Ownership cheat sheet
description: The rules, the common errors, and the smallest fix for each.
---

Ownership is the idea that makes Rust different. This page is the short version.

## The rules

1. Every value has one owner.
2. When the owner goes out of scope, the value is dropped.
3. You may have many immutable references (`&T`) **or** one mutable reference
   (`&mut T`), never both at once.
4. References may not outlive the value they point at.

## Move

```rust
let name = String::from("Ada");
let other = name;
// println!("{name}"); // error[E0382]: use of moved value
```

`String` owns heap memory. Assignment moves ownership to `other`; `name` is no
longer valid.

`Copy` types (integers, `bool`, `char`, small tuples of `Copy` types) copy
instead of moving. `String`, `Vec`, and most structs do not implement `Copy`.

## Borrow instead of move

```rust
fn length(text: &str) -> usize {
    text.len()
}

let name = String::from("Ada");
let n = length(&name);
println!("{name} still works: {n}");
```

`&name` borrows. The function promises not to keep the reference after it
returns. If it needs to keep the text, it should take `String`.

## Mutate through a borrow

```rust
fn finish(task: &mut Task) {
    task.done = true;
}

let mut task = Task::new("milk");
finish(&mut task);
```

The caller must declare the value `mut`, and the function takes `&mut Task`.

## The borrow rule in one line

Many readers **or** one writer. Not both.

```rust
let mut items = vec![1, 2, 3];
let first = &items[0];
// items.push(4); // error[E0502]: cannot borrow as mutable
println!("{first}");
```

The immutable borrow is still alive at the `push`. Move the read before the
write, or scope the borrow.

## Slices

```rust
fn total(values: &[i64]) -> i64 {
    values.iter().sum()
}

let numbers = vec![1, 2, 3];
assert_eq!(total(&numbers), 6);
```

`&[T]` is a borrowed view of a list. `&str` is a borrowed view of text. Both let
a function read without taking ownership.

## Common errors and fixes

| Error | Meaning | Fix |
|---|---|---|
| `E0382: use of moved value` | the value was moved | borrow it, clone it, or return it |
| `E0502: cannot borrow as mutable` | a reader is still alive | end the read first, or split the data |
| `E0499: more than one mutable borrow` | two writers at once | scope one borrow, or use one at a time |
| `E0597: does not live long enough` | a reference outlives its owner | return an owned value, or keep the owner alive |
| `E0505: cannot move out while borrowed` | a borrow is still in use | drop the borrow before the move |

## When to clone

Clone when the value must be owned in two places and the data is small or the
clarity is worth it. Do not clone on every compiler error; first ask whether a
borrow would do. In a web handler, cloning a small title into a page struct is
normal. Cloning a whole list on every request is a decision to measure.

## Structs that own text

```rust
struct Task {
    title: String, // owns its text
}

fn label(task: &Task) -> &str {
    &task.title // borrows from the task
}
```

If a struct stores text that outlives the function that created it, it needs
`String`. A `&str` field would need a lifetime parameter, which the app avoids
by owning its strings.

## The compiler is the teacher

When the borrow checker rejects a program, read the first error and the value it
names. The fix is usually one of:

1. borrow instead of move,
2. end the borrow earlier,
3. return an owned value,
4. split the struct so two fields can be borrowed separately.

Lifetimes are the compiler's way of writing those rules down. The app in this
book avoids explicit lifetime annotations by owning its data.
