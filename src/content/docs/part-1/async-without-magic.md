---
title: Async without magic
description: Understand lazy futures, await, a Tokio runtime, spawned tasks, and async tests.
---

Waiting is expensive when a thread has nothing to do. Async Rust lets one thread start several operations, park them while they wait, and resume them when they are ready. The program still runs one piece of code at a time on that thread; it does not sit idle during a wait.

The core idea is small. An `async fn` does not run when called. It returns a future, a value that describes work to do. A runtime polls the future until it finishes. `.await` is where the current task pauses and lets the runtime run something else.

We will pause two timers, run them together, spawn a task, and test the whole thing with Tokio.

## New words

| Word | Meaning |
| --- | --- |
| Async | Code that can pause and resume without blocking its thread. |
| Future | A value representing work that may not be finished yet. |
| Poll | Asking a future whether it is ready to make progress. |
| `.await` | Pause the current task until a future finishes. |
| Runtime | The system that polls futures and schedules tasks. |
| Executor | The part of a runtime that runs ready tasks on threads. |
| Task | A future scheduled by the runtime, often with `spawn`. |
| `#[tokio::main]` | A macro that starts a Tokio runtime around `main`. |
| `tokio::spawn` | Start a task in the background and return a handle. |
| `JoinHandle` | A handle used to await a spawned task's result. |
| `join!` | Poll several futures together and collect their results. |
| Blocking | Occupying a thread so it cannot run other tasks. |

## A future is lazy

```rust title="src/main.rs"
use std::time::Duration;
use tokio::time::sleep;

async fn pause(label: &str, ms: u64) -> &str {
    sleep(Duration::from_millis(ms)).await;
    label
}

fn main() {
    pause("first", 10);
}
```

`async fn` returns a future. Calling `pause` builds the future but does not run the sleep. The compiler warns:

```console
$ cargo check
warning: unused implementer of `Future` that must be used
 --> src/main.rs:9:5
  |
9 |     pause("first", 10);
  |     ^^^^^^^^^^^^^^^^^^
  |
  = note: futures do nothing unless you `.await` or poll them
```

The warning is the whole rule. A future is a recipe, not a meal. Something must drive it. The `Future` trait has a `poll` method that returns `Pending` while waiting or `Ready` with the result. Most code never calls `poll` directly; `.await` and the runtime do it.

A test can show the laziness without a runtime:

```rust title="src/main.rs"
#[test]
fn a_future_does_nothing_until_awaited() {
    let count = std::cell::Cell::new(0);
    let future = async {
        count.set(count.get() + 1);
    };
    assert_eq!(count.get(), 0);
    drop(future);
    assert_eq!(count.get(), 0);
}
```

Creating the async block changes nothing. Dropping the future before awaiting it also changes nothing.

## A runtime drives it

`.await` is only allowed inside an async function or block. This is a compile error:

```rust title="src/main.rs"
fn main() {
    sleep(Duration::from_millis(1)).await;
}
```

Compile it and the error names the rule.

```console
$ cargo check
error[E0728]: `await` is only allowed inside `async` functions and blocks
 --> src/main.rs:4:37
  |
3 | fn main() {
  | --------- this is not `async`
4 |     sleep(Duration::from_millis(1)).await;
  |                                     ^^^^^ only allowed inside `async` functions and blocks
```

The fix is to make `main` async and give it a runtime:

```rust title="src/main.rs"
use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn pause(label: &str, ms: u64) -> &str {
    sleep(Duration::from_millis(ms)).await;
    label
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    let (first, second) = tokio::join!(pause("first", 100), pause("second", 100));
    println!("{first}, {second} after {:?}", start.elapsed());
}
```

`#[tokio::main]` rewrites `main` into a normal function that starts a Tokio runtime and blocks on the async body. Tokio is a dependency:

```toml title="Cargo.toml"
[dependencies]
tokio = { version = "1.54.1", features = ["macros", "rt-multi-thread", "time"] }
```

`macros` provides `#[tokio::main]`, `rt-multi-thread` provides the runtime, and `time` provides `sleep`. `tokio::join!` polls both futures on the same task and returns both results.

```console
$ cargo run
first, second after 101.322097ms
```

Two 100 ms sleeps finished in about 100 ms, not 200 ms. The first future reached its sleep and returned `Pending`; the runtime switched to the second. Your timing will differ by a few milliseconds.

Blocking breaks this. `std::thread::sleep` does not yield to the runtime; it stops the whole thread:

```rust
async fn blocking_pause(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}
```

If both joined futures call that function, the two waits stack up: the first
sleep blocks the thread, so the second cannot start. Use `tokio::time::sleep`
for waiting. For unavoidable blocking work, use `tokio::task::spawn_blocking` so it runs on a separate thread.

## Spawn and join

`tokio::join!` works when the set of futures is known. `tokio::spawn` starts a task independently and returns a `JoinHandle`:

```rust title="src/main.rs"
#[tokio::main]
async fn main() {
    let handle = tokio::spawn(async {
        tokio::time::sleep(Duration::from_millis(50)).await;
        String::from("spawned")
    });

    println!("{}", handle.await.unwrap());
}
```

The spawned future must be `'static` and `Send`: it may outlive the current function and may run on another thread. Borrowing a local `String` fails:

```rust
async fn example() {
    let name = String::from("Ada");
    let handle = tokio::spawn(async {
        println!("{name}");
    });
    handle.await.unwrap();
}
```

```console
$ cargo check
error[E0373]: async block may outlive the current function, but it borrows `name`, which is owned by the current function
help: to force the async block to take ownership of `name`, use the `move` keyword
```

`async move` fixes it by moving the value into the task. `handle.await` waits for the task and returns a `Result`, because a spawned task can panic or be cancelled.

## Test async code

`#[tokio::test]` gives each test its own runtime:

```rust title="src/main.rs"
#[tokio::test]
async fn both_pauses_return_their_labels() {
    let (first, second) = tokio::join!(pause("a", 10), pause("b", 20));
    assert_eq!((first, second), ("a", "b"));
}
```

The test runner gives each test a runtime.

```console
$ cargo test
running 2 tests
test tests::a_future_does_nothing_until_awaited ... ok
test tests::both_pauses_return_their_labels ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
```

The tests use short sleeps so they finish quickly. The lazy-future test needs no runtime at all.

## If something went wrong

**`await is only allowed inside async functions and blocks`** (`E0728`): make the function `async`, or put the `.await` inside an async block. `main` also needs a runtime such as `#[tokio::main]`.

**`unused implementer of Future that must be used`**: the future was created but never awaited or spawned. Add `.await`, pass it to `join!`, or call `tokio::spawn`.

**`async block may outlive the current function`** (`E0373`): a spawned task borrowed a local value. Use `async move` or clone the value into the task.

**`there is no reactor running`**: async code that needs Tokio's timers or IO ran without a Tokio runtime. Start one with `#[tokio::main]`, `#[tokio::test]`, or `Runtime::new`.

## Going deeper

<details>
<summary>Concurrency is not parallelism</summary>

Concurrency means several tasks make progress by taking turns. Parallelism means several tasks run at the same instant on different cores. A multi-thread Tokio runtime can do both, but async itself only gives you the taking-turns part. CPU-heavy work still needs a separate thread or `spawn_blocking`.

</details>

<details>
<summary>Cancellation happens on drop</summary>

Dropping a future stops it at its next suspension point. `tokio::select!` uses this to race several futures and keep the first result. The other futures are dropped, so cleanup must not assume every task runs to completion. This is the async version of a cancelled request.

</details>

Futures wait without blocking, and the runtime decides when to resume them. That is enough async to build the server later.

Next: [the first app test](/learn-rust-web/part-2/the-first-app-test/).
