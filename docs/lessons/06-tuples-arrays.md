# Lesson 06 · Tuples, arrays, and indexing

[Course map](../COURSE.md) · [Русская версия](../ru/lessons/06-tuples-arrays.md)

## Goal

Use a tuple to group values with different types and an array to store a fixed number of values of the same type. Read an element by index after checking its position.

## Example

Keep a queue label and the message counts for three buckets together. Take the two values out of the tuple and show the count in the second bucket.

```rust
fn main() {
    let summary: (char, [u32; 3]) = ('A', [3, 7, 0]);
    let (queue, counts) = summary;

    println!("Queue: {queue}");
    println!("Second bucket: {}", counts[1]);
}
```

Run from the repository root.

```sh
cargo run --quiet -p lesson-06 --bin lesson-06
```

Expected output.

```text
Queue: A
Second bucket: 7
```

## Tuples

`(char, [u32; 3])` describes a tuple with two fields. Each position has its own type. Use `summary.0` to access the first field by position, or `let (queue, counts) = summary;` to give names to both fields. This is called destructuring.

## Arrays and bounds

`[u32; 3]` is an array of exactly three `u32` values. Its indices are `0`, `1`, and `2`. Square brackets can contain a variable index such as `counts[index]`. The index has type `usize` and `counts.len()` gives the number of elements.

Check that an input index is smaller than the length before using it. An invalid index that is evaluated at runtime causes Rust to panic.

## Common mistakes

- Count from zero. The second element is at index `1`.
- Use a strict upper bound. An index equal to the length already falls outside the array.
- Read both fields of the returned tuple. A zero count can belong to a valid bucket.

## Your practice

Open [the exercise file](../../lessons/06-tuples-arrays/src/bin/practice-06.rs). Replace `todo!` in `bucket_count(counts: [u32; 3], index: usize) -> (bool, u32)`. The starter reads a zero-based bucket index followed by three nonnegative message counts.

1. For an index inside the array, return a tuple with `true` and the count at that index. A bucket can contain zero messages.

2. For an index outside the array, return `(false, 0)` without indexing the array.

3. Keep the existing output format `Found: BOOL, messages: N`.

### Check from the repository root

```sh
cargo run --quiet -p lesson-06 --bin practice-06 -- 2 3 7 0
cargo run --quiet -p lesson-06 --bin practice-06 -- 3 3 7 0
cargo test -p lesson-06 --test practice -- --ignored
```

The two runs should print these lines in order.

```text
Found: true, messages: 0
Found: false, messages: 0
```

The lesson is complete when the practice test passes and you can explain why index `2` reads the last bucket while index `3` is out of bounds. Explain how the Boolean distinguishes the two results when the count is zero.

[Rust Book · Compound types](https://doc.rust-lang.org/book/ch03-02-data-types.html#compound-types)
