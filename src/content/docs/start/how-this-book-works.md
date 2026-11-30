---
title: How this book works
description: The test loop, the Git loop, and how to read the code and errors.
---

The book has two kinds of steps. The First Rust steps teach one language idea
with a small program and a test. The app steps add one behavior to the todo app
with a test. Both use the same loop.

We describe the behavior, write a test for it, and run the test. The test
fails. Then we write the smallest code that makes it pass, run the test again,
clean up, and commit.

That loop repeats until the app is done. A failing test is a clear next step,
which helps when the language and the web are both new.

## The loop in detail

1. **State the behavior.** One sentence, in plain words.
2. **Write the test.** The test says what the app should do, in code.
3. **Run it.** `cargo test` builds the project and runs every test.
4. **Read the failure.** The compiler may complain before the test can run.
   Either way, the message points at something specific.
5. **Make it pass.** Write the smallest change that turns the failure into a
   pass.
6. **Clean up.** Rename, move, or simplify now that the behavior is protected.
7. **Save the step.** Commit the working state in Git.

Some steps skip the cleanup because there is nothing to clean. None skip the
test.

## The Git loop

Git appears from the first working state onward. You will see a short sequence
at the end of most steps:

```console
$ git status
$ git diff
$ git add src/domain.rs
$ git commit -m "Add title validation"
```

The commands are not decoration. `status` tells you what changed, `diff` shows
how, `add` chooses what goes into the snapshot, and `commit` saves it. We repeat
the sequence until it is automatic.

## Reading the code

Rust does not care about the order of items in a file. This book uses one order
in finished files: types, their `impl` blocks, `main`, other functions, then
tests. While building, add code where the step says; a full listing may group it
for reading.

Code blocks that belong to a file have a title bar:

```rust title="src/domain.rs"
pub fn validate_title(raw: &str) -> Result<String, String> {
    let title = raw.trim();

    if title.is_empty() {
        return Err("Task cannot be empty.".to_string());
    }

    Ok(title.to_string())
}
```

The title tells you where the code lives. Sometimes a block shows only part of a
file. The prose says what was left out, and an ellipsis (`...`) marks the gap.
We never hide lines without telling you.

Terminal blocks start each command with `$`:

```console
$ cargo test
```

Type the part after `$`. The lines below it are output. Your paths, timings, and
commit hashes will differ from the book's. When that matters, the sentence after
the block says so.

## Reading errors

Rust errors are long because they contain a location and an explanation. Read
them in this order:

1. The first line, which names the problem.
2. The arrow, which points at the file, line, and column.
3. The caret line, which shows the exact text Rust is complaining about.
4. The note or help line, which often suggests a fix.

You do not need to understand every word. Start with the first line and the
arrow, and work outward.

A test failure is different from a compiler error. If the program compiled and a
test ran, the output shows `left` and `right`, or the panic message. That means
the code works but disagrees with the test. Fix the code or the expectation, not
the compiler.

## When you are stuck

Run the test again and read the first error, not the last. One mistake often
causes a pile of messages, and fixing the first can make the rest disappear.

Check that you are in the project folder. Check the spelling of names. Compare
your code with the block character by character. If a type or word is new, look
it up in the glossary at the back.

Then take a break. A compiler message that looks impossible at night often reads
clearly in the morning.

## What “Going deeper” is for

Some steps end with folded sections:

<details>
<summary>An example</summary>

This text is optional. It explains a piece of background that is interesting but
not required for the next step.

</details>

Read them if you are curious. Skip them if you want to keep building. The app
works either way.

Next: [Rust for programmers](/learn-rust-web/start/rust-for-programmers/).
