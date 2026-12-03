# Lesson 01 · Your first Cargo project

[Course map](../COURSE.md) · [Русская версия](../ru/lessons/01-first-cargo-project.md)

## What you will learn

Run a Rust program with Cargo, read a variable binding and an `if` expression, and return a string from a function. These are enough to turn a couple of configuration values into a message.

Use Rust 1.85 or newer. This lesson uses the Rust 2024 edition and has no external dependencies.

## Example

The root `Cargo.toml` lists the packages in the workspace. The lesson's own `Cargo.toml` names its package `lesson-01`. Cargo builds that package and starts the program in [`src/main.rs`](../../lessons/01-first-cargo-project/src/main.rs).

```rust
fn main() {
    let local = true;
    let port = if local { 8080 } else { 80 };

    println!("Configured port: {port}");
}
```

Run from the repository root.

```sh
cargo run --quiet -p lesson-01
```

Expected output.

```text
Configured port: 8080
```

- `fn main()` is the starting point of the executable.
- `let local = true` binds a Boolean value to a name. The compiler infers the type from `true`.
- `if` is an expression. When `local` is true, the first branch supplies `8080` as the value of `port`. The other branch supplies `80` when `local` is false.
- `println!` inserts the value of `port` into the message and writes one line to standard output. Use `format!` when a caller needs the message as a `String`.

## Your practice

Implement `readiness_message(service: &str, ready: bool) -> String` in [`src/lib.rs`](../../lessons/01-first-cargo-project/src/lib.rs). The function receives a service name as text and a Boolean flag. A caller could use the returned message when displaying the service's readiness.

1. Trim whitespace from both ends of the name. An empty name after trimming returns `invalid service name`.

2. When `ready` is true, return `<name>: ready`. Use the trimmed name in place of `<name>`.

3. When `ready` is false, return `<name>: not ready`, also using the trimmed name.

Return the text with no newline. Keep the function signature and the practice tests as supplied.

### Common mistakes

- `println!` prints the text and returns `()`. Choose `format!` to build the string the function returns.
- A semicolon after the last expression discards its value. Leave that semicolon off when using the last expression as the return value.
- Check whether the name is empty after trimming it. A name containing only spaces or tabs must follow the same rule as an empty string.

### Check from the repository root

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo test -p lesson-01 --test practice -- --ignored
cargo clippy --workspace --all-targets -- -D warnings
```

The workspace test run checks the executable. Run the practice tests with `--ignored` to check your function. They report the `todo!` placeholder on a fresh checkout.

The lesson is complete when the example prints the expected line, all four practice tests pass, formatting and Clippy pass, and you can explain what `if` produces and how `format!` differs from `println!`.

[Cargo in The Rust Programming Language](https://doc.rust-lang.org/book/ch01-03-hello-cargo.html)
