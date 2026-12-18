# Rust Step by Step

Learn Rust from basic types and variables to building and operating a backend service with HTTP and PostgreSQL. Each lesson pairs a runnable example with one practice exercise and tests that check your implementation.

[English course map](docs/COURSE.md) · [Карта курса на русском](docs/ru/COURSE.md)

## Start

Use Rust 1.85 or newer with Cargo. The project uses Rust 2024.

```sh
git clone https://github.com/ziqq/rust_step_by_step.git
cd rust_step_by_step
cargo test --workspace
cargo run --quiet -p lesson-01 --bin lesson-01
```

The example prints four values.

```text
Temperature: -3
Distance: 2.5
Raining: true
Grade: A
```

## Lessons

1. **Basic types and variables** · [English](docs/lessons/01-data-types.md) · [Русский](docs/ru/lessons/01-data-types.md) · [Example and exercise files](lessons/01-data-types)
2. **Arithmetic, comparisons, and numeric conversions** · [English](docs/lessons/02-numeric-operations.md) · [Русский](docs/ru/lessons/02-numeric-operations.md) · [Example and exercise files](lessons/02-numeric-operations)
3. **Boolean expressions and if** · [English](docs/lessons/03-boolean-if.md) · [Русский](docs/ru/lessons/03-boolean-if.md) · [Example and exercise files](lessons/03-boolean-if)
4. **Loops and ranges** · [English](docs/lessons/04-loops-ranges.md) · [Русский](docs/ru/lessons/04-loops-ranges.md) · [Example and exercise files](lessons/04-loops-ranges)
5. **Functions, parameters, and return values** · [English](docs/lessons/05-functions.md) · [Русский](docs/ru/lessons/05-functions.md) · [Example and exercise files](lessons/05-functions)
6. **Tuples, arrays, and indexing** · [English](docs/lessons/06-tuples-arrays.md) · [Русский](docs/ru/lessons/06-tuples-arrays.md) · [Example and exercise files](lessons/06-tuples-arrays)
7. **Ownership, moves, and Copy** · [English](docs/lessons/07-ownership.md) · [Русский](docs/ru/lessons/07-ownership.md) · [Example and exercise files](lessons/07-ownership)
8. **Shared and mutable borrowing** · [English](docs/lessons/08-borrowing.md) · [Русский](docs/ru/lessons/08-borrowing.md) · [Example and exercise files](lessons/08-borrowing)
9. **String, string slices, and UTF-8** · [English](docs/lessons/09-strings-utf8.md) · [Русский](docs/ru/lessons/09-strings-utf8.md) · [Example and exercise files](lessons/09-strings-utf8)
10. **Vectors** · [English](docs/lessons/10-vectors.md) · [Русский](docs/ru/lessons/10-vectors.md) · [Example and exercise files](lessons/10-vectors)
11. **Hash maps** · [English](docs/lessons/11-hash-maps.md) · [Русский](docs/ru/lessons/11-hash-maps.md) · [Example and exercise files](lessons/11-hash-maps)

Start with types and variables, then learn operators, conditions, loops, and functions. From there the course moves through ownership, collections, data modeling, errors, tests, and async Rust to a PostgreSQL-backed chat service you can deploy and diagnose.

## Practice

Read the lesson, run its example, and implement the exercise in the lesson package. For lesson 01, the workspace test run checks the example. Run the learner test explicitly when you are ready.

```sh
cargo test -p lesson-01 --test practice -- --ignored
```

## Checks

From the repository root, use Cargo, rustfmt, and Clippy to check the workspace.

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## Telegram

Follow the lessons in [English](https://t.me/rust_step_by_step) or [Russian](https://t.me/rust_step_by_step_ru).
