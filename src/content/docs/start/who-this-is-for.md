---
title: Who this is for
description: You can program in another language. You have never written Rust. That is enough.
---

This book is for someone who can already write code in another language and has
never written Rust. You know what a variable, a function, a loop, and a list
are. You may have used classes, interfaces, exceptions, or a garbage collector.
None of that is assumed to be Rust-shaped.

We build a complete todo web app: signup, login, per-user tasks, password
reset, forms, SQLite, and a test suite. Rust is the language, but the app is the
reason the language matters.

## What you should already know

- how to write a function and call it
- variables, `if`, loops, and lists
- how to use a terminal to run a command
- how to open and edit a text file

You do **not** need:

- Rust, Cargo, or rust-analyzer
- Git
- HTML, CSS, or JavaScript
- HTTP, SQL, or async programming

Every one of those is introduced where the build needs it.

## What you will learn

By the end you can:

- read and write small Rust programs
- explain ownership and borrowing without fear
- use structs, enums, `Option`, `Result`, traits, and modules
- write unit tests and HTTP tests
- build and test a server-rendered web app with axum and Askama
- store data in SQLite with SQLx
- add accounts, sessions, password reset, CSRF, and per-user authorization
- run formatting, clippy, and a release build

## How to know you are ready

If you can write a function that takes a list of names and returns the names in
upper case, in any language, you are ready. The first part of the book teaches
the Rust version of that shape one small step at a time.

If you have never programmed at all, this is not the right first book. Start
with a gentle introduction to programming, then come back. The book will still
be here.

## The deal

We write a test before each behavior. We run it, read the failure, and add the
smallest code that makes it pass. Then we clean up and commit.

Rust's compiler is strict, and that is useful. It points at the exact line and
often suggests the fix. The book teaches you to read those messages instead of
fearing them.

Next: [see what you will build](/learn-rust-web/start/what-you-will-build/).
