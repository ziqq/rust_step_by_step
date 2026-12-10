# Lesson 05 · Functions, parameters, and return values

[Course map](../COURSE.md) · [Русская версия](../ru/lessons/05-functions.md)

## Goal

Define a function with typed parameters. Call it with arguments, store the returned value, and use that value in `main`.

## Example

A chat service may read a delay in minutes and pass it to a timer measured in seconds. This example converts two minutes and prints the result.

```rust
fn main() {
    let seconds = minutes_to_seconds(2);
    println!("Wait: {seconds} seconds");
}

fn minutes_to_seconds(minutes: u32) -> u32 {
    minutes * 60
}
```

Run the example from the repository root.

```sh
cargo run --quiet -p lesson-05 --bin lesson-05
```

Expected output.

```text
Wait: 120 seconds
```

## Read the function signature

In `fn minutes_to_seconds(minutes: u32) -> u32`, `fn` declares a function, `minutes: u32` names and types its parameter, and `-> u32` declares the return type. In the call `minutes_to_seconds(2)`, `2` is the argument. Inside this call, the parameter `minutes` has the value `2`.

For multiple parameters, write each name and type separately and put commas between them. Arguments fill the parameters in order. If two parameters have the same type, swapping their arguments can compile and give the wrong result.

## Return a value

The final expression `minutes * 60` supplies the result of the function. The call in `main` evaluates to that result, which `let seconds` stores. An explicit `return value;` can end a function early.

## Common mistakes

- A semicolon at the end of the final expression discards its value. If the signature promises `u32`, the compiler reports a type mismatch.
- Keep the calculation in the function and print its result in `main`. `println!` writes to the terminal. The caller needs the value to use it in another calculation or decision.
- Check the order of arguments with the same type. Use different numbers when trying the program so an accidental swap shows up in the result or the chosen branch.

## Your practice

Open [the exercise file](../../lessons/05-functions/src/bin/practice-05.rs). Its command-line code already reads both arguments, calls the function, and prints the returned number. Replace the `todo!` in `fn retry_delay(attempt: u32, base_seconds: u32) -> u32`. Use a base delay from `1` to `60` seconds.

1. For retry attempts `1`, `2`, and `3`, return the attempt number multiplied by the base delay.

2. For attempt `0` or any attempt above `3`, return `0`. In this exercise, `0` means the service schedules no retry.

3. Use the value in `main` to print exactly one line in the existing format `Retry delay: N`.

### Check from the repository root

```sh
cargo run --quiet -p lesson-05 --bin practice-05 -- 2 5
cargo run --quiet -p lesson-05 --bin practice-05 -- 4 5
cargo test -p lesson-05 --test practice -- --ignored
```

The first two commands should print these lines, respectively.

```text
Retry delay: 10
Retry delay: 0
```

The lesson is complete when the practice test passes and you can point to the parameters, arguments, and return value. Explain why attempt `3` schedules a retry and attempt `4` does not.

[Rust Book · Functions](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html)
