---
title: Ownership and moves
description: Learn why each Rust value has one owner, what a move does, and how clone and Copy differ.
---

Every language decides when memory is released. Some use a garbage collector that watches values and frees them later. Rust uses ownership: every value has one owner, and when that owner leaves scope, the value is freed. The check happens at compile time, so no collector runs beside the program.

The cost is a new rule. The benefit is that use after free, double free, and uncoordinated writes disappear from safe code. We will move a `String` into a function, lose access to it, and fix the program in two ways.

## New words

| Word | Meaning |
| --- | --- |
| Stack | A fast, fixed-size area for function calls and small local values. |
| Heap | A pool for data whose size is decided while the program runs. |
| Allocation | Reserving a block of heap memory. |
| Pointer | A value that holds the address of another value. |
| Owner | The binding responsible for a value. |
| Ownership | The rule that each value has exactly one owner. |
| Move | Passing ownership to another binding or function. |
| Clone | An explicit deep copy that creates a second owner. |
| `Copy` | A trait for types that can be copied bit for bit. |
| Scope | The block in which a binding is alive. |
| Drop | The cleanup Rust runs when an owner leaves scope. |
| Garbage collector | A runtime system that finds unused memory later. |

## Stack and heap

The stack is like a pile of trays. Each function call gets a frame holding values whose size is known at compile time: integers, booleans, characters, and the small bookkeeping parts of a `String`. When the function returns, the frame is removed.

The heap is a large open area. For data that can grow, the program asks the allocator for a block. The allocator returns a pointer; the stack stores that pointer with a length and a capacity.

```rust
let title = String::from("Two Owls");
```

For this `String`, the stack holds the pointer, the current length, and the capacity. The heap holds `Two Owls`. Copying only the stack part would create two pointers to one heap block. If both owners freed it, the program would free the same memory twice.

A move copies the stack bookkeeping and marks the old binding as no longer the owner. The heap bytes stay put. One owner remains, so one free remains.

## A value has one owner

```rust title="src/main.rs"
fn main() {
    let title = String::from("Two Owls");
    let moved = title;
    println!("{moved}");
    println!("{title}");
}
```

Compile it and the compiler stops at the second use.

```console
$ cargo check
error[E0382]: borrow of moved value: `title`
 --> src/main.rs:5:16
  |
2 |     let title = String::from("Two Owls");
  |         ----- move occurs because `title` has type `String`, which does not implement the `Copy` trait
3 |     let moved = title;
  |                 ----- value moved here
4 |     println!("{moved}");
5 |     println!("{title}");
  |                ^^^^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let moved = title.clone();
  |                      ++++++++
```

The old name is empty after the move. `println!` borrows its arguments, so using `title` is a borrow of a moved value. The suggested fix is explicit:

```rust
let moved = title.clone();
```

`clone()` allocates new heap space and copies the characters. Both names now own separate strings. The cost is visible in the source.

Some types do not move. Integers, booleans, characters, and small combinations of them implement `Copy`:

```rust
let pages = 3;
let copy = pages;
println!("{pages} and {copy}");
```

Both names work because copying an `i32` is a cheap bit copy with no heap data. `Copy` promises that duplicating the bits leaves two valid values. `String` cannot make that promise because it owns heap memory.

## Functions take and return ownership

A parameter works like a binding. Passing a `String` moves it into the function. Write the test first:

```rust title="src/main.rs"
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_keeps_words() {
        assert_eq!(slug(String::from("  Two Owls  ")), "two-owls");
    }
}
```

Run the test before the function exists.

```console
$ cargo test
warning: unused import: `super::*`
error[E0425]: cannot find function `slug` in this scope
 --> src/main.rs:9:20
  |
9 |         assert_eq!(slug(String::from("  Two Owls  ")), "two-owls");
  |                    ^^^^ not found in this scope
...
error: could not compile `ownership` (bin "ownership" test) due to 1 previous error
```

Add the function:

```rust title="src/main.rs"
fn slug(title: String) -> String {
    title.trim().to_lowercase().replace(' ', "-")
}
```

`title` is moved into `slug`. The function trims and lowercases it, then builds a new slug. The input is dropped at the end of the function; the returned `String` is new.

If the caller still needs the original, clone before the call:

```rust title="src/main.rs"
fn main() {
    let title = String::from("  Two Owls  ");
    let slug = slug(title.clone());
    println!("{slug}");
    println!("[{title}]");

    let pages = 3;
    let copy = pages;
    println!("{pages} and {copy}");
}
```

The clone and the copy sit side by side.

```console
$ cargo run
two-owls
[  Two Owls  ]
3 and 3
```

The clone kept the spaces in `title`; the slug has the cleaned form. The integer copy kept both names. The same syntax behaves differently because the types differ.

The test passes because it passes a temporary `String`. That value is moved into the function and dropped there; no caller needs it afterwards.

## When a borrow blocks a move

A reference, written `&`, lets code look at a value without taking ownership. While a reference is alive, the value cannot be moved.

```rust title="src/main.rs"
fn main() {
    let title = String::from("Two Owls");
    let view = &title;
    let moved = title;
    println!("{view} {moved}");
}
```

Compile it and the error names the borrow and the move.

```console
$ cargo check
error[E0505]: cannot move out of `title` because it is borrowed
 --> src/main.rs:4:17
  |
3 |     let view = &title;
  |                ------ borrow of `title` occurs here
4 |     let moved = title;
  |                 ^^^^^ move out of `title` occurs here
5 |     println!("{view} {moved}");
  |                ---- borrow later used here
  |
help: consider cloning the value if the performance cost is acceptable
```

The move is blocked because `view` still needs the data. Keep both values with a clone:

```rust
let view = &title;
let moved = title.clone();
println!("{view} {moved}");
```

Alternatively, finish using `view` before moving `title`. The borrow ends at its last use, which the next page explores.

## If something went wrong

**`borrow of moved value`** (`E0382`): clone before the move if both names are needed, or move only after the old name's last use.

**`cannot move out of ... because it is borrowed`** (`E0505`): a reference is alive at the move. Clone the value or end the borrow first.

**`use of moved value` in a loop**: each pass moves the same outer value. Clone inside the loop, or move it once before the loop.

**`the trait bound String: Copy is not satisfied`**: `String` owns heap data and cannot be `Copy`. Use `.clone()` for an explicit copy.

## Going deeper

<details>
<summary>What happens at the end of a scope?</summary>

Rust runs a value's cleanup code if it has one. `String` frees its heap block, and a value that contains other values drops them too. Local variables drop in reverse declaration order; contained values drop in declaration order. You can implement `Drop` for cleanup such as closing a file.

</details>

<details>
<summary>Shared ownership is opt-in</summary>

`Rc<T>` and `Arc<T>` let several owners share one value and count how many are alive. They are useful for graphs and shared configuration, and they bring their own rules. One owner is the default because it is simple and fast.

</details>

The move errors now have names and fixes. Next, references let a function look at a value without taking it away.

Next: [borrowing and references](/learn-rust-web/part-1/borrowing-and-references/).
