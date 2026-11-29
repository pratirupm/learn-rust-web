---
title: Who this is for
description: The Rust you should know, the tools you need, and what this book assumes.
---

This book is for someone who has written a little Rust and wants to see what
happens when that Rust answers a browser. We build a complete todo web app, not
a toy that prints once and exits.

You do not need web experience. Words like request, response, status code,
form, and redirect are introduced where they first matter. You do not need
async experience either. The first async function arrives with a test and a
plain-language explanation.

## What you should already know

- variables, `mut`, and shadowing
- functions, `if`, `match`, and loops
- `struct`, `enum`, and `impl`
- `Option`, `Result`, and the `?` operator
- `Vec`, `String`, and `&str`
- how to write a `#[test]` and run `cargo test`
- how to create a Cargo project
- enough Git to commit a file

If some of that is missing, [_Learn Rust with Tests_](https://pratirupm.github.io/learn-rust-with-tests/)
covers it by building a terminal todo app. This book starts where that one
ends, but you can join here if you have equivalent practice.

## What you do not need

- JavaScript or a frontend framework
- HTML or CSS experience
- SQL or database experience
- async Rust or tokio experience
- a cloud account or a domain name

Everything runs on your computer. The app stores data in a file next to the
project and serves pages on `127.0.0.1`.

## How to know you are ready

Try this small program in a scratch folder:

```rust
fn main() {
    let items = vec!["milk", "rust"];
    let upper: Vec<String> = items.iter().map(|item| item.to_uppercase()).collect();
    println!("{upper:?}");
}
```

If you can read it, run it with `cargo run`, and explain why `items` is still
usable after the loop, you have enough Rust. If the iterator chain is new, the
book explains the chains it uses; you can also read the closures chapter of the
Rust Book first.

## The deal

We write a test before each behavior. We run it, read the failure, and add the
smallest code that makes it pass. Then we clean up and commit. No step asks you
to paste a finished file and move on.

The book is cumulative. Each page assumes the previous page's code is in your
project. Keep your editor open, run the commands, and read the output.

Next: [see what you will build](/learn-rust-web/start/what-you-will-build/).
