# Rust code style

The book teaches readable web Rust. These are house conventions, not compiler
rules. `rustfmt` formats but does not reorder items, so a person checks this
list.

## File order

Unless the file is tiny and has no types, use this order:

1. Inner docs and crate attributes (`//!`, `#![...]`)
2. `mod` declarations
3. `use` imports and re-exports
4. Constants and statics
5. Type definitions (`struct`, `enum`, `trait`, aliases)
6. Inherent `impl` blocks
7. Trait `impl` blocks
8. `fn main` first among free functions
9. Other free functions
10. `#[cfg(test)] mod tests` last

Inside an `impl`:

1. Constructors such as `new`
2. Read-only methods
3. Mutating methods
4. Display and other helpers

Trait implementations are separate `impl` blocks, after the inherent ones.

## Imports

- Group `std`, external crates, then crate modules, with a blank line between
  groups.
- Let `rustfmt` sort inside a group.
- Import the names you use; avoid `use foo::*` in application code.

## Readability

- Prefer small functions, roughly 25 lines or fewer.
- Keep nesting to three levels or fewer.
- Return early instead of nesting an `if` inside an `else`.
- Use `?` for expected errors in request paths. Use `unwrap` only in tests or
  where the value is a proven invariant.
- Prefer `&str` for reading text and `String` for owning it.
- Do not clone or allocate a `String` unless ownership requires it.
- Name things with whole words: `todo_list`, not `tl`.
- Comments explain why, not what. Delete comments that repeat the code.
- Test names are sentences. One behavior per test.
- Keep tests last.

## Web conventions

- Handlers return `Result<Response, AppError>`; errors convert through `?`.
- Extractors that consume the request body (`Form`, `Json`) come last.
- Every mutation is `POST`, then `303 See Other`, then `GET`.
- Validation failures re-render with `422` and keep the draft text.
- Missing rows become `AppError::NotFound`, not a panic.
- SQL values are always bound with `.bind()`. Never format user input into a
  query.
- Runtime `sqlx::query` and `query_as` are used in the book. The compile-time
  `query!` macros need a database URL at build time and are not part of the
  first path.
- Background or CPU-heavy work goes in `tokio::task::spawn_blocking`; request
  paths stay async.
- Keep shared state cheap to clone. `SqlitePool` is already a handle.

## Checks

```console
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
```

Then read the changed file once as a person who has never seen Rust. If a line
needs a second pass to understand, simplify it.

## Chapter checklist

- [ ] Code blocks follow the file order above.
- [ ] Placement instructions match the block (`above main`, `inside impl`).
- [ ] No needless `clone`, `to_string`, or `unwrap`.
- [ ] No nested block deeper than three levels.
- [ ] Every code block is followed by a sentence explaining it.
- [ ] `cargo fmt`, strict clippy, and the tests pass.
