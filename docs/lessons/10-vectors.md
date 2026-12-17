# Lesson 10 · Vectors

[Course map](../COURSE.md) · [Русская версия](../ru/lessons/10-vectors.md)

## Goal

Create a vector, append values, and inspect its length. Build a bounded page of message IDs from a borrowed slice.

## Example

A chat client stores a short ordered list of message IDs. Add one ID and inspect positions inside and outside the vector.

```rust
fn main() {
    let mut ids = vec![101_u64, 104];
    ids.push(107);

    println!("IDs: {ids:?}");
    println!("Length: {}", ids.len());
    println!("Third ID: {:?}", ids.get(2));
    println!("Fourth ID: {:?}", ids.get(3));
}
```

Run from the repository root.

```sh
cargo run --quiet -p lesson-10 --bin lesson-10
```

Expected output.

```text
IDs: [101, 104, 107]
Length: 3
Third ID: Some(107)
Fourth ID: None
```

## Grow a vector

A `Vec<T>` stores values of one type `T`. In this example `101_u64` makes the type `Vec<u64>`. Use `vec![...]` when you have initial elements and `Vec::new()` when you will add them later. Declare the binding with `let mut` so `push()` can append to the vector. `len()` counts elements currently stored.

## Read a vector and borrow its elements

The first valid index is zero. `get(i)` returns `Some(...)` with a reference when the element exists and `None` when it is missing. Square-bracket indexing panics outside the vector. You can also pass `&ids` to a function that takes `&[u64]`. The slice borrows the elements while the caller owns the vector.

Inside that function, `for &id in ids` reads each value in order. The pattern copies each `u64` from a shared reference, leaving the input untouched.

## Common mistakes

- Use `len()` for the number of elements. `capacity()` measures how many elements can fit before growing the buffer.
- Finish using references into a vector before calling `push()`. Growth can relocate its elements.
- Apply the page limit to the result after filtering by the cursor. Start with `Vec::new()` so a very large limit by itself does not reserve a huge buffer.

## Your practice

Open [the exercise file](../../lessons/10-vectors/src/bin/practice-10.rs). Replace `todo!` in `collect_page(ids: &[u64], after: u64, limit: usize) -> Vec<u64>`. The command-line arguments are the cursor ID, the page limit, and zero or more message IDs in increasing order.

1. Return up to `limit` IDs strictly greater than `after`, in input order. Start with the earliest eligible ID.

2. Return an empty vector for a zero limit, an empty input, or no eligible IDs. If fewer eligible IDs remain than the limit, return all of them.

3. Build the result in a new vector. Keep the starter’s `Page:` output.

### Check from the repository root

```sh
cargo run --quiet -p lesson-10 --bin practice-10 -- 104 2 101 104 107 112 120
cargo run --quiet -p lesson-10 --bin practice-10 -- 104 0 101 104 107
cargo test -p lesson-10 --test practice -- --ignored
```

Expected output from the two runs, in order.

```text
Page: [107, 112]
Page: []
```

The lesson is complete when the test passes and you can explain how an empty vector grows into a page and why the cursor ID is excluded.

[Rust Book · Vectors](https://doc.rust-lang.org/book/ch08-01-vectors.html)
