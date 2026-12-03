# Lesson 01 · Basic types and variables

[Course map](../COURSE.md) · [Русская версия](../ru/lessons/01-data-types.md)

## Goal

Read a few lines of Rust, choose a type for each value, and print the values. A type tells the compiler what kind of value it is and which operations make sense for it.

## Before you start

You need Rust 1.85 or newer. Run the commands from the repository root, the directory containing the top-level `Cargo.toml`.

```sh
rustc --version
cargo --version
```

`rustc` is the compiler. Cargo invokes it to build and run the examples in this course.

## Example

```rust
fn main() {
    let temperature: i32 = -3;
    let distance: f64 = 2.5;
    let raining = true;
    let grade: char = 'A';

    println!("Temperature: {temperature}");
    println!("Distance: {distance}");
    println!("Raining: {raining}");
    println!("Grade: {grade}");
}
```

```sh
cargo run --quiet -p lesson-01 --bin lesson-01
```

Expected output.

```text
Temperature: -3
Distance: 2.5
Raining: true
Grade: A
```

## Four basic types

| Type | Meaning | Example |
| --- | --- | --- |
| `i32` | A signed whole number | `-3` |
| `f64` | A number that can have a fractional part | `2.5` |
| `bool` | A value that is either true or false | `true` |
| `char` | A single Unicode scalar value, such as a letter | `'A'` |

`let temperature: i32 = -3` gives the name `temperature` to `-3` and explicitly specifies the type. The colon separates the name from its type. In `let raining = true`, Rust infers `bool` from `true`. You can read the two forms in the same way once you know how Rust chose the type.

`fn main()` marks where the program starts. For this lesson, write your lines between its braces. Each `println!` prints one line, replacing a name in braces inside the text with its value.

## Common mistakes

- Use a decimal point in a fractional number. `2.5` is a floating-point literal, and `2` is an integer literal.
- Put a `char` in single quotes. Double quotes make a text literal.
- Copy Boolean values as `true` or `false`. Spelling and case are part of the syntax.

For example, consider this line on its own.

```rust
let grade: char = "A";
```

Here is the relevant part of the compiler message.

```text
error[E0308]: mismatched types
expected `char`, found `&str`
```

Read `expected` as the type you wrote in the declaration and `found` as the type Rust saw on the right. `&str` is the type of the text literal here. We'll study text in its own lesson.

## Your practice

Open [the practice file](../../lessons/01-data-types/src/bin/practice.rs). Replace the placeholder inside `main` with a parking garage report built from four variables. Give each variable a meaningful name and an explicit type.

1. Store the floor `-2` as `i32`.

2. Store the walking distance `1.5` as `f64`.

3. Store the gate's open status `false` as `bool`.

4. Store the zone `'Б'` as `char`. Use the Cyrillic letter shown here.

Print the variables on separate lines, with this spelling and order.

```text
Floor: -2
Distance (km): 1.5
Open: false
Zone: Б
```

### Check from the repository root

```sh
cargo run --quiet -p lesson-01 --bin practice
cargo test -p lesson-01 --test practice -- --ignored
```

The exercise test compares your program's output with the four expected lines. It fails while the placeholder is still present. The lesson is complete when the test passes and you can explain the four types, why `raining` in the example is a `bool`, and how the quotes in `'A'` and `"A"` affect the type.

[Rust Book · Data Types](https://doc.rust-lang.org/book/ch03-02-data-types.html)
