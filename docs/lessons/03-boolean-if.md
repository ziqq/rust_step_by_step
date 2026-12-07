# Lesson 03 · Boolean expressions and if

[Course map](../COURSE.md) · [Русская версия](../ru/lessons/03-boolean-if.md)

## Goal

Combine `bool` values and comparisons, then choose a branch with `if`. Use an `if` expression to assign a value when each branch produces one.

## Example

A chat client has a draft. It can send the draft when it is online and sending is enabled. Otherwise, a draft stays in the client.

```rust
fn main() {
    let has_draft = true;
    let is_online = false;
    let sending_paused = false;
    let can_send = has_draft && is_online && !sending_paused;

    let status = if can_send {
        "send"
    } else if has_draft {
        "keep draft"
    } else {
        "nothing to send"
    };

    println!("Status: {status}");
}
```

Run from the repository root.

```sh
cargo run --quiet -p lesson-03 --bin lesson-03
```

Expected output.

```text
Status: keep draft
```

## Combine conditions

| Operator | Result |
| --- | --- |
| `a && b` | True when both conditions are true |
| `a \|\| b` | True when at least one condition is true, including when both are true |
| `!a` | Reverses the Boolean value of `a` |

Rust evaluates the left side of `&&` and `||` first. With `&&`, a false left side already determines the result. With `||`, a true left side already determines it. In those cases Rust skips the right side.

## Choose a branch and use its value

Rust checks the `if` condition, then each `else if` condition in order, and runs the first branch whose condition is true. `else` is the fallback when the conditions are all false. In the example, the client is offline, so `can_send` is false and the `has_draft` branch supplies `"keep draft"`.

The text at the end of each branch becomes the value of `status`. The branches supply the same type. The semicolon that ends the `let` declaration goes after the full `if` expression.

## Common mistakes

- Use a `bool` as the condition. To check a count, write a comparison such as `count > 0`.
- Put conditions that take priority first. A matching earlier branch skips the later branches.
- Use parentheses when mixing `&&` and `||` to show which conditions belong together.
- Leave the final value of each branch as an expression. A semicolon after that value turns it into a statement and makes the block yield `()`.

## Your practice

Open [the practice file](../../lessons/03-boolean-if/src/bin/practice-03.rs). The starter prepares three Booleans from command-line flags. Work below its comment and print one stock-check status.

1. When `paused` is true, print `Status: paused`, including when a stock warning is present.

2. Otherwise, when `low_stock` or `expired_items` is true, print `Status: inspect`. Both warnings together also request inspection.

3. When the check is active and both warnings are false, print `Status: ready`.

### Check from the repository root

The first `--` separates Cargo options from flags for your program. A supplied flag sets its Boolean to `true`. The others stay `false`.

```sh
cargo run --quiet -p lesson-03 --bin practice-03 -- --low-stock
cargo run --quiet -p lesson-03 --bin practice-03 -- --paused --expired-items
cargo test -p lesson-03 --test practice -- --ignored
```

For the first two commands, expect the following lines respectively.

```text
Status: inspect
Status: paused
```

The exercise test also runs the binary without flags, with each warning alone, and with both warnings. The lesson is complete when the test passes and you can explain why a paused check wins over a warning.

[Rust Book · If Expressions](https://doc.rust-lang.org/book/ch03-05-control-flow.html#if-expressions) · [Rust Reference · Lazy Boolean Operators](https://doc.rust-lang.org/reference/expressions/operator-expr.html#lazy-boolean-operators)
