# Lesson 07 · Ownership, moves, and Copy

[Course map](../COURSE.md) · [Русская версия](../ru/lessons/07-ownership.md)

## Goal

Trace who owns a value through a function call and return. Recognize when assignment or a call copies a value.

## Example

An in-memory routing example passes a draft and a queue number to a function, then uses the returned draft and the original number.

```rust
fn main() {
    let draft = String::from("Hello");
    let queue = 3_u32;
    let routed = route(draft, queue);

    println!("Routed draft: {routed}");
    println!("Queue in caller: {queue}");
}

fn route(draft: String, queue: u32) -> String {
    println!("Routing to queue {queue}");
    draft
}
```

Run from the repository root.

```sh
cargo run --quiet -p lesson-07 --bin lesson-07
```

Expected output.

```text
Routing to queue 3
Routed draft: Hello
Queue in caller: 3
```

## Ownership and moves

A `String` owns its text buffer. When the owner goes out of scope, Rust drops the value and releases its resources. In `route(draft, queue)`, the string moves into the function's `draft` parameter. The final expression returns it, and `routed` becomes its new owner.

Assignment follows the same rule for `String`. The following standalone example intentionally fails to compile.

```rust
fn main() {
    let original = String::from("Draft");
    let queued = original;

    println!("{queued}");
    println!("{original}");
}
```

The second print produces error `E0382` because the assignment moved the string to `queued`. Read through the new binding after a move.

## Values with Copy

`u32` implements `Copy`. The call copies `queue` into the parameter and leaves the original usable. `bool` and `char` also implement `Copy`. A tuple is `Copy` when every field is `Copy`, so a tuple containing a `String` moves when passed by value.

## Common mistakes

- Store or use the returned string. Returning it to the caller doesn't make the original binding usable again.
- Use `clone()` only when you need a second owned string. It copies the text buffer.
- Keep ownership and mutability separate. If the function needs to change its owned string, mark its parameter as `mut`.

## Your practice

Open [the exercise file](../../lessons/07-ownership/src/bin/practice-07.rs). Replace `todo!` in `prepare_retry(text: String, attempt: u32) -> String`. The starter moves the draft into the function and still uses the attempt number afterward.

1. For a nonempty draft on attempt `2` or later, append the exact suffix ` [retry]` to the owned string and return it.

2. Return empty drafts unchanged. Return the original text unchanged on attempts `0` and `1`.

3. Keep the existing two-line output and use the returned string. Work with the owned string and avoid cloning it.

Use `is_empty()` to check for empty text and `push_str()` to append a suffix to a mutable `String`.

### Check from the repository root

```sh
cargo run --quiet -p lesson-07 --bin practice-07 -- 1 'Hello'
cargo run --quiet -p lesson-07 --bin practice-07 -- 2 'Hello'
cargo test -p lesson-07 --test practice -- --ignored
```

Expected output from the two practice runs, in order.

```text
Attempt: 1
Draft: Hello
Attempt: 2
Draft: Hello [retry]
```

The lesson is complete when the test passes and you can explain where ownership of the draft goes at the call and at the return. Explain why `attempt` remains usable in `main`.

[Rust Book · What is Ownership?](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
