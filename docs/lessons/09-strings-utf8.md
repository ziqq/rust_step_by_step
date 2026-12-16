# Lesson 09 · String, string slices, and UTF-8

[Course map](../COURSE.md) · [Русская версия](../ru/lessons/09-strings-utf8.md)

## Goal

Read owned text through a string slice. Use UTF-8 boundaries to return a prefix of the original message.

## Example

Build a message in a `String`, borrow it as `&str`, and measure it in two units.

```rust
fn main() {
    let mut message = String::from("Hi");
    message.push_str(" 🌍");
    let text = message.as_str();

    println!("Bytes: {}", text.len());
    println!("Scalar values: {}", text.chars().count());
    println!("Prefix: {}", &text[..2]);
}
```

Run from the repository root.

```sh
cargo run --quiet -p lesson-09 --bin lesson-09
```

Expected output.

```text
Bytes: 7
Scalar values: 4
Prefix: Hi
```

## Owned text and a borrowed view

`String` owns a growable UTF-8 buffer. `push_str()` appends text to that buffer. `&str` is a shared view into UTF-8 text. It can refer to a literal, a whole `String`, or a range within one. `as_str()` borrows the whole message, and `&text[..2]` borrows the first two bytes.

## Find a UTF-8 boundary

`len()` counts bytes. `chars().count()` counts Unicode scalar values, the units represented by Rust's `char`. In the example, `H`, `i`, and the space take one byte each, and `🌍` takes four. The byte positions `0`, `1`, `2`, `3`, and `7` are valid slice boundaries.

Use `char_indices()` to get the starting byte offset of each scalar value. This loop is a fragment to place inside `main`.

```rust
for (byte, scalar) in "Я🌍!".char_indices() {
    println!("{byte}: {scalar}");
}
```

The offsets are `0`, `2`, and `6`. The end of the string is also a valid boundary, at `text.len()` for a string named `text`.

## Common mistakes

- Use a byte offset in `&text[..end]`. If the offset lands inside a multibyte value, the slice operation panics.
- Keep spaces and combining marks in the slice when they fall within the limit. A visible letter may use multiple scalar values. For example, an `e` followed by a combining acute accent uses two `char` values.
- Return `&str` borrowed from the input. The message owner can keep using the original text.

## Your practice

Open [the exercise file](../../lessons/09-strings-utf8/src/bin/practice-09.rs). Replace `todo!` in `preview(text: &str, limit: usize) -> &str`. The command-line arguments are the maximum number of Unicode scalar values and the message text.

1. Return a slice from the start of the original message with at most `limit` values of type `char`. Keep the exact text included in the slice, including spaces.

2. Return the whole input when it fits. An empty input or a zero limit gives an empty slice.

3. Return a borrowed slice and keep the existing `Preview:` output. Skip allocation and extra markers.

### Check from the repository root

```sh
cargo run --quiet -p lesson-09 --bin practice-09 -- 3 'Привет'
cargo run --quiet -p lesson-09 --bin practice-09 -- 2 'A🌍B'
cargo test -p lesson-09 --test practice -- --ignored
```

Expected output from the two runs, in order.

```text
Preview: При
Preview: A🌍
```

The lesson is complete when the test passes and you can explain how `char_indices()` helps find a valid UTF-8 byte boundary.

[Rust Book · String slices](https://doc.rust-lang.org/book/ch04-03-slices.html#string-slices) · [Rust Book · UTF-8](https://doc.rust-lang.org/book/ch08-02-strings.html) · [Standard library · char_indices](https://doc.rust-lang.org/std/primitive.str.html#method.char_indices)
