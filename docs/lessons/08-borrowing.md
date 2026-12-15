# Lesson 08 · Shared and mutable borrowing

[Course map](../COURSE.md) · [Русская версия](../ru/lessons/08-borrowing.md)

## Goal

Read through a shared reference and update through a mutable reference. Keep ownership of the value in the caller.

## Example

Read the first unread count, clear it through a mutable reference, and read the same array again.

```rust
fn main() {
    let mut unread = [3, 7, 0];
    println!("Before: {}", first_count(&unread));

    clear_first(&mut unread);
    println!("After: {}", first_count(&unread));
}

fn first_count(unread: &[u32; 3]) -> u32 {
    unread[0]
}

fn clear_first(unread: &mut [u32; 3]) {
    unread[0] = 0;
}
```

Run from the repository root.

```sh
cargo run --quiet -p lesson-08 --bin lesson-08
```

Expected output.

```text
Before: 3
After: 0
```

## Borrowing for reading and writing

In `first_count(&unread)`, the parameter `&[u32; 3]` can read the array. The caller still owns it. Multiple shared borrows of the same value can be active together.

The call `clear_first(&mut unread)` lends exclusive access to the array while the function updates it. The binding in `main` is declared with `let mut` so Rust allows the mutable borrow. After the call, the caller can borrow the array again and read the updated count.

## When borrows overlap

The following standalone example intentionally fails to compile.

```rust
fn main() {
    let mut unread = [3, 7, 0];
    let view = &unread;
    let edit = &mut unread;
    edit[0] = 0;
    println!("{}", view[0]);
}
```

The shared reference `view` is still needed at the final print. The mutable borrow overlaps it, so Rust reports `E0502`. Move the print before creating `edit` so the last use of `view` comes first.

## Common mistakes

- Match the call to the parameter type. Use `&unread` for a shared reference and `&mut unread` for a mutable one.
- Use `let mut` on the binding you want to borrow mutably. Exclusive access comes from `&mut`.
- Check the index before reading it and check the count before subtracting. The test covers both a missing bucket and an empty bucket.

## Your practice

Open [the exercise file](../../lessons/08-borrowing/src/bin/practice-08.rs). Replace `todo!` in `mark_one_read(unread: &mut [u32; 3], index: usize) -> bool`. The starter reads a zero-based bucket index and three unread counts. It prints the updated array through a shared reference after the call.

1. If the index is in range and its count is positive, subtract one from that count and return `true`. Keep the other counts unchanged.

2. If the index is out of range or its count is zero, return `false` and leave the whole array unchanged.

3. Update the caller's array through the supplied reference and keep the existing two-line output.

### Check from the repository root

```sh
cargo run --quiet -p lesson-08 --bin practice-08 -- 1 3 1 0
cargo run --quiet -p lesson-08 --bin practice-08 -- 3 3 1 0
cargo test -p lesson-08 --test practice -- --ignored
```

Expected output from the two runs, in order.

```text
Marked: true
Unread: 3, 0, 0
Marked: false
Unread: 3, 1, 0
```

The lesson is complete when the practice test passes and you can explain why `print_counts(&unread)` can read the array after `mark_one_read(&mut unread, index)` updates it.

[Rust Book · References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)
