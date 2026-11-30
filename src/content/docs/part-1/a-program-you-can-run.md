---
title: A program you can run
description: Install Rust, create a Cargo package, print a greeting, and save the first commit.
---

You already know how to make a program do something in another language. Rust asks for a little setup before it runs anything. We start with the smallest useful thing: a program that prints a line, a test that checks a fact, and a Git commit that keeps the result.

The tools are ordinary. A compiler turns text into a program. Cargo builds Rust projects and fetches published code. Git records versions of your files. By the end, you will have a folder you can run, test, and save.

## New words

| Word | Meaning |
| --- | --- |
| Terminal | A text window where you type commands. |
| Command | A program name plus any words or paths you give it. |
| Compiler | A program that turns source code into a binary or reports errors. |
| Source code | The text you write in files such as `src/main.rs`. |
| Binary | An executable file the computer can run. |
| Cargo | Rust's build tool and package manager. |
| Package | A Cargo project described by `Cargo.toml`. |
| Crate | One compilation unit, either a library or a binary. |
| Function | A named block that can take inputs and produce a result. |
| Macro | Code that expands into other code before compiling; a `!` marks the call. |
| Test | A function that states a fact and fails when the fact is false. |
| Git | A version control program that records snapshots. |
| Repository | A folder Git watches, including its hidden history. |
| Commit | A saved snapshot in Git with a message. |

## Install and check the tools

The installer is `rustup`. On Linux or macOS:

```console
$ curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

On Windows, download `rustup-init.exe` from [rustup.rs](https://rustup.rs/), run it, and open a new terminal. The new terminal matters because the installer changes the folders your shell searches for programs.

Ask each tool for its version:

```console
$ rustc --version
rustc 1.99.1 (58cf8f9c3 2026-10-13)
$ cargo --version
cargo 1.99.1 (5f94df478 2026-08-27)
$ git --version
git version 2.56.1
```

`rustc` is the compiler. `cargo` calls it and adds project management. If Git is missing, install it with your system package manager. Patch numbers can differ; each command must print a version.

## Create a package

```console
$ cargo new hello --vcs none
    Creating binary (application) `hello` package
note: see more `Cargo.toml` keys and their definitions at https://doc.rust-lang.org/cargo/reference/manifest.html
$ cd hello
$ ls
Cargo.toml  src
```

`Cargo.toml` describes the package and `src` holds the code. `--vcs none` tells Cargo not to create Git history for us. Run the program Cargo wrote:

```console
$ cargo run
   Compiling hello v0.1.0 (/tmp/opencode/hello)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.13s
     Running `target/debug/hello`
Hello, world!
```

Cargo compiled `src/main.rs` into `target/debug/hello`, then ran the binary. Replace the file with:

```rust title="src/main.rs"
// Comments are notes for people; the compiler skips them.

fn main() {
    let greeting = "Hello";
    let name = "reader";
    let message = format!("{greeting}, {name}!");
    println!("{message}");

    let answer = 40 + 2;
    println!("The answer is {answer}");
}
```

`fn main()` is where the program starts. `let` creates a named value. `format!` builds text and `println!` writes a line. The `!` means both are macros: the compiler expands them before building. The braces in the string are replaced by the named values.

```console
$ cargo run
   Compiling hello v0.1.0 (/tmp/opencode/hello)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.08s
     Running `target/debug/hello`
Hello, reader!
The answer is 42
```

`40 + 2` is an expression: it produces `42`. Comments start with `//` and continue to the end of the line.

## Write the first test

Add this below `main`:

```rust title="src/main.rs"
#[cfg(test)]
mod tests {
    #[test]
    fn arithmetic_holds() {
        assert_eq!(2 + 2, 5);
    }
}
```

`#[cfg(test)]` builds the module only for tests. `mod tests` names the box. `#[test]` marks a test, and `assert_eq!` panics when the two values differ. A panic is how a test reports failure.

```console
$ cargo test
running 1 test
test tests::arithmetic_holds ... FAILED

thread 'tests::arithmetic_holds' (...) panicked at src/main.rs:18:9:
assertion `left == right` failed
  left: 4
 right: 5

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The output names the test, the file, and both values. Change `5` to `4` and run it again:

```console
$ cargo test
running 1 test
test tests::arithmetic_holds ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The test passes and the behavior is recorded.

## Save the state with Git

```console
$ printf '/target\n' > .gitignore
$ git init
Initialized empty Git repository in /tmp/opencode/hello/.git/
$ git add .gitignore Cargo.toml Cargo.lock src/main.rs
$ git commit -m "Print a greeting"
[main (root-commit) 363beab] Print a greeting
 4 files changed, 34 insertions(+)
$ git status
On branch main
nothing to commit, working tree clean
```

`git init` creates the repository. `git add` stages files for the next snapshot, and `git commit` saves it. `.gitignore` keeps build output out of the repository. Commit `Cargo.lock` for a binary because it records exact dependency versions. Your hash will differ.

## If something went wrong

**`cargo: command not found`**: close the terminal, open a new one, and check again. The installer changes your shell path.

**`error: could not find Cargo.toml`**: run `cd hello` first.

**`assertion left == right failed`**: the test ran and found different values. Decide which value is wrong and change the code or the expectation.

**`fatal: not a git repository`**: run `git init` in the package root.

**`nothing to commit, working tree clean`**: the files already match the last commit.

## Going deeper

<details>
<summary>Package, crate, and binary</summary>

A package is the folder with `Cargo.toml`. A crate is one compiled unit. This package has one binary crate at `src/main.rs`. Adding `src/lib.rs` gives the same package a library crate that other code can call.

</details>

<details>
<summary>Why the exclamation mark?</summary>

A function call looks like `println("hi")`. The `!` makes `println` a macro: it receives the format string and values as syntax, checks them at compile time, and expands into printing code. Macros can accept a variable number of arguments with type checking.

</details>

The program runs, the test passes, and the state is saved. Next, values and functions give it something to work with.

Next: [values and functions](/learn-rust-web/part-1/values-and-functions/).
