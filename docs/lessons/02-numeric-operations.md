# Lesson 02 · Arithmetic, comparisons, and numeric conversions

[Course map](../COURSE.md) · [Русская версия](../ru/lessons/02-numeric-operations.md)

## Goal

Use operators to calculate new values. Predict what division returns for integers and for floating-point numbers, and use comparisons to produce a `bool`.

## Example

Two pages of chat history contain five and two messages. The example calculates the total and the average per page. A comparison checks whether the first page is larger.

```rust
fn main() {
    let first_page: i32 = 5;
    let second_page: i32 = 2;
    let pages: i32 = 2;

    let total = first_page + second_page;
    let whole = total / pages;
    let remainder = total % pages;
    let average = total as f64 / pages as f64;
    let first_page_is_larger = first_page > second_page;

    println!("Total: {total}");
    println!("Whole part: {whole}");
    println!("Remainder: {remainder}");
    println!("Average: {average}");
    println!("First page is larger: {first_page_is_larger}");
}
```

Run from the repository root.

```sh
cargo run --quiet -p lesson-02 --bin lesson-02
```

Expected output.

```text
Total: 7
Whole part: 3
Remainder: 1
Average: 3.5
First page is larger: true
```

## Arithmetic

| Operator | Operation | Example |
| --- | --- | --- |
| `+` | Addition | `5 + 2` gives `7` |
| `-` | Subtraction | `5 - 2` gives `3` |
| `*` | Multiplication | `5 * 2` gives `10` |
| `/` | Division | `7 / 2` gives `3` with integers |
| `%` | Remainder | `7 % 2` gives `1` |

Integer division drops the fractional part and moves the result toward zero. For example, `-7 / 2` gives `-3`. For `7 / 2`, the quotient is `3` and the remainder is `1`, so `3 * 2 + 1` gets back to `7`.

## Convert before dividing

Use `as f64` to turn each `i32` operand into an `f64` before division. In the example, this gives `3.5`. If Rust divides the integers first, it already has `3`. Converting that result to `f64` produces `3.0`.

## Comparisons

A comparison produces `true` or `false`. Use `>` and `<` for strict comparisons, `>=` and `<=` to include equality, `==` for equal values, and `!=` for different values. In the example, `5 > 2` produces `true`.

## Common mistakes

- Convert both sides of a mixed integer and floating-point operation to the intended type. An `i32 / f64` expression is a type error.
- Convert before division when the result needs the fractional part.
- Use `==` for equality. In a `let` declaration, `=` gives the variable its initial value.
- Use a nonzero divisor for integer `/` and `%`. A zero divisor makes the operation fail.

## Your practice

Open [the practice file](../../lessons/02-numeric-operations/src/bin/practice-02.rs). It supplies the fare `15`, the fee `2`, the number of people `4`, and a per-person limit of `4`. Replace the placeholder print with a report calculated from these values.

1. Add the fare and the fee to get the total.

2. Find the whole share per person and the remainder from splitting the total.

3. Calculate the fractional share as `f64`.

4. Compare the fractional share with the per-person limit. A share equal to the limit fits.

Print the five lines in this order.

```text
Total: 17
Whole per person: 4
Remainder: 1
Share: 4.25
Within limit: false
```

### Check from the repository root

```sh
cargo run --quiet -p lesson-02 --bin practice-02
cargo test -p lesson-02 --test practice -- --ignored
```

The exercise test checks the entire report, including the case where the whole share fits the limit and the fractional share exceeds it. The lesson is complete when that test passes and you can explain why converting before division preserves the fractional part.

[Rust Book · Numeric Operations](https://doc.rust-lang.org/book/ch03-02-data-types.html#numeric-operations) · [Rust by Example · Casting](https://doc.rust-lang.org/rust-by-example/types/cast.html)
