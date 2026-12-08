# Lesson 04 · Loops and ranges

[Course map](../COURSE.md) · [Русская версия](../ru/lessons/04-loops-ranges.md)

## Goal

Use `for` to visit a range of numbers and `while` to repeat work while a condition is true. Choose the correct range boundary and keep a running total.

## Example

A chat client labels three pages. It then prints a countdown for two remaining items.

```rust
fn main() {
    for page in 1..=3 {
        println!("Page: {page}");
    }

    let mut remaining = 2;
    while remaining > 0 {
        println!("Remaining: {remaining}");
        remaining -= 1;
    }
}
```

Run from the repository root.

```sh
cargo run --quiet -p lesson-04 --bin lesson-04
```

Expected output.

```text
Page: 1
Page: 2
Page: 3
Remaining: 2
Remaining: 1
```

## Visit a range with for

The `for` loop gives `page` the next number on each iteration. A range starts at its left boundary. The spelling of the operator determines its right boundary.

| Range | Numbers visited |
| --- | --- |
| `1..3` | `1`, `2` |
| `1..=3` | `1`, `2`, `3` |
| `1..=0` | None |

Use `..=` when the last number participates in the calculation. An empty range runs the body zero times.

## Repeat while a condition holds

Rust checks `remaining > 0` before each iteration. When `remaining` becomes `0`, the loop ends. `let mut` allows the value to change. `remaining -= 1` subtracts one from the current value and stores the result.

Rust also has `loop`, which repeats without checking a condition at the top. Put `break` at the point where it should stop.

## Common mistakes

- Check whether the end belongs to the range. Testing only odd limits can hide a missing even endpoint in this exercise.
- In a `while` loop, update the value that controls the condition so that execution can reach the stopping point.
- Put a running total before the loop so that it survives each iteration. Print it once after the loop.

## Your practice

Open [the practice file](../../lessons/04-loops-ranges/src/bin/practice-04.rs). The starter provides `limit` from the command line. Work below its comment. The exercise uses integer limits from `-100` through `100`.

1. Visit the numbers from `1` through `limit`, including the end.

2. Add only the even numbers to a running total. An empty range gives a total of `0`.

3. Print one line in the format `Even sum: N` with your total in place of `N`.

### Check from the repository root

The first `--` separates Cargo options from the argument to your program.

```sh
cargo run --quiet -p lesson-04 --bin practice-04 -- 6
cargo run --quiet -p lesson-04 --bin practice-04 -- 0
cargo test -p lesson-04 --test practice -- --ignored
```

The first two commands should print these lines respectively.

```text
Even sum: 12
Even sum: 0
```

The test also covers negative limits, a range with one odd number, and larger limits. The lesson is complete when the test passes and you can explain why an even end must be included and why an empty range leaves the sum at zero.

[Rust Book · Repetition with Loops](https://doc.rust-lang.org/book/ch03-05-control-flow.html#repetition-with-loops) · [Rust Reference · Range Expressions](https://doc.rust-lang.org/reference/expressions/range-expr.html)
