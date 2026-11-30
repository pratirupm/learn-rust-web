---
title: Values and functions
description: Name values, choose types, write functions, and steer them with if and loops.
---

A receipt is a small pile of facts: a name, a price, a count, and whether tax applies. Rust wants each fact to have a type, and it wants to know whether the fact can change. Those two habits remove many mistakes before the program runs.

We will build a receipt line and a small sum, meeting the scalar types, owned and borrowed text, functions, and loops along the way.

## New words

| Word | Meaning |
| --- | --- |
| Binding | A name attached to a value with `let`. |
| Immutable | Cannot change after creation. |
| Mutable | Can change; the binding needs `mut`. |
| Shadowing | Reusing a name with a new `let`. |
| Type | The kind of value a name holds. |
| `i64` | A signed 64-bit whole number. |
| `usize` | An unsigned integer used for lengths and indexes. |
| `bool` | A truth value: `true` or `false`. |
| `char` | One Unicode character in single quotes. |
| `String` | Owned, growable UTF-8 text. |
| `&str` | A borrowed view of text. |
| Function | A named block that takes inputs and returns a value. |
| Parameter | A name in a definition for one input. |
| Argument | The value passed for a parameter. |
| Return type | The type after `->`, describing the result. |
| Expression | Code that produces a value. |
| Statement | An instruction that produces no value. |
| Range | A start and end that produce a sequence. |

## Bindings and change

```rust
let price = 250;
let mutable_price = 300;
let mut total = 0;
total += price;
```

A basic `let` binding is immutable. `mut` allows assignment later. Shadowing is different: a second `let` with the same name creates a new binding and can change the type.

```rust
let label = "tea";
let label = label.to_uppercase();
let label = label.len();
```

After the third line, `label` is a `usize` length. The earlier text is no longer reachable by that name. Shadowing helps when a value passes through a few forms.

## Types and text

| Type | Holds | Example |
| --- | --- | --- |
| `i64` | Signed 64-bit integer | `let price: i64 = 250;` |
| `usize` | Non-negative index or length | `let count: usize = 2;` |
| `bool` | `true` or `false` | `let taxable = true;` |
| `char` | One Unicode character | `let mark = 'T';` |

Use `i64` for money in cents: it has wide range and can go negative for refunds. `usize` is what `.len()` returns and what indexing uses. It cannot be negative.

Text has two common forms. A literal such as `"tea"` is a `&str`: a borrowed view of characters stored in the binary. A `String` owns its characters and can grow:

```rust
let literal: &str = "tea";
let owned: String = String::from("tea");
let also_owned = literal.to_string();
```

A function can accept `&str` and return `String` when it must hand back new text. Characters use single quotes and strings use double quotes; they are different types.

## A function and its test

Write the test before the function:

```rust title="src/main.rs"
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_taxable_line_adds_ten_percent() {
        assert_eq!(
            receipt_line("tea", 250, 2, true),
            "2 x tea: 550 cents, tax due"
        );
    }
}
```

`use super::*` lets the test see the code above it. Run the test:

```console
$ cargo test
warning: unused import: `super::*`
...
error[E0425]: cannot find function `receipt_line` in this scope
  --> src/main.rs:10:13
   |
10 |             receipt_line("tea", 250, 2, true),
   |             ^^^^^^^^^^^^ not found in this scope
...
error: could not compile `values` (bin "values" test) due to 1 previous error
```

The warning disappears once the test can see the function. Add it above the tests:

```rust title="src/main.rs"
fn receipt_line(name: &str, unit_cents: i64, quantity: usize, taxable: bool) -> String {
    let subtotal = unit_cents * quantity as i64;
    let tax = if taxable { subtotal / 10 } else { 0 };
    let note = if taxable { "tax due" } else { "no tax" };
    format!("{quantity} x {name}: {} cents, {note}", subtotal + tax)
}
```

The parameters are `name: &str`, `unit_cents: i64`, `quantity: usize`, and `taxable: bool`. The arrow says it returns `String`. `quantity as i64` converts the count because Rust does not mix integer types in arithmetic. Integer division makes tax 10 percent. The final `format!` expression is returned without the word `return`.

Add a second test for an untaxed line, then run them:

```rust title="src/main.rs"
    #[test]
    fn a_plain_line_has_no_tax() {
        assert_eq!(
            receipt_line("bread", 400, 1, false),
            "1 x bread: 400 cents, no tax"
        );
    }
```

Both cases now live beside the function they check.

```console
$ cargo test
running 2 tests
test tests::a_taxable_line_adds_ten_percent ... ok
test tests::a_plain_line_has_no_tax ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The two receipt tests pass. The range test arrives below.

## Expressions, if, and loops

An expression produces a value; a statement performs an action and produces nothing. The last expression in a block is the block's value. That is why `if` can sit on the right of a `let`:

```rust
let note = if taxable { "tax due" } else { "no tax" };
```

Both branches must have the same type, because the compiler must know the type of `note` before running the program.

Loops repeat work. This function adds every number from 1 through a limit:

```rust title="src/main.rs"
fn sum_to(limit: usize) -> i64 {
    let mut total = 0_i64;
    for number in 1..=limit {
        total += number as i64;
    }
    total
}
```

`1..=limit` is an inclusive range: it produces `1` through `limit`. `1..limit` would stop before `limit`. `mut` is required because the loop changes `total`. Add the test:

```rust title="src/main.rs"
    #[test]
    fn a_range_adds_every_number() {
        assert_eq!(sum_to(3), 6);
    }
```

`1 + 2 + 3` is 6. The test checks the loop boundary, where off-by-one errors live.

Run all three tests:

```console
$ cargo test
running 3 tests
test tests::a_plain_line_has_no_tax ... ok
test tests::a_range_adds_every_number ... ok
test tests::a_taxable_line_adds_ten_percent ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The receipt and range behaviors pass together.

## Run the whole program

```rust title="src/main.rs"
fn main() {
    println!("{}", receipt_line("tea", 250, 2, true));
    println!("1 + 2 + 3 = {}", sum_to(3));
}
```

It calls the two functions and prints their results.

```console
$ cargo run
2 x tea: 550 cents, tax due
1 + 2 + 3 = 6
```

The test and `main` call the same function, so the printed result is the behavior the test protects.

## If something went wrong

**`cannot assign twice to immutable variable`** (`E0384`): add `mut` to the binding. The compiler's help block shows the edit.

**``if` and `else` have incompatible types`**: both branches must produce the same type.

**`expected String, found &str`**: either accept `&str` if the function only reads the text, or call `.to_string()` at the call site.

**`cannot find function`** (`E0425`): the function is missing, misspelled, or inside `mod tests` instead of at file scope.

**`mismatched types` near a cast**: remove the cast if both sides already match, or add one if they do not. Rust will not guess between integer types.

## Going deeper

<details>
<summary>Integer overflow and casts</summary>

A debug build panics when arithmetic passes the type's range; a release build wraps around. `as` converts but does not check range, so a large `u64` can become negative when cast to `i64`. For values that might not fit, use `i64::try_from` and handle the error.

</details>

<details>
<summary>Why not index a string?</summary>

Rust strings are UTF-8, and a character can take several bytes. `text[0]` could land inside a character, so Rust rejects it. Use `.chars()` for characters or `.bytes()` for bytes.

</details>

The receipt prints and the tests pass. Next, ownership explains which values can be used again and which cannot.

Next: [ownership and moves](/learn-rust-web/part-1/ownership-and-moves/).
