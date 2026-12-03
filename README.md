# Rust Step by Step

Learn Rust from your first Cargo project to building and operating a backend service with HTTP and PostgreSQL. Each lesson pairs a runnable example with one practice exercise and tests that check your implementation.

[English course map](docs/COURSE.md) · [Карта курса на русском](docs/ru/COURSE.md)

## Start

Use Rust 1.85 or newer with Cargo. The project uses Rust 2024.

```sh
git clone https://github.com/ziqq/rust_step_by_step.git
cd rust_step_by_step
cargo test --workspace
cargo run --quiet -p lesson-01
```

The example prints one line.

```text
Configured port: 8080
```

## Lessons

1. **Your first Cargo project** · [English](docs/lessons/01-first-cargo-project.md) · [Русский](docs/ru/lessons/01-first-cargo-project.md) · [Example and exercise files](lessons/01-first-cargo-project)

Start with Cargo, variables, branches, and functions. The course then moves through ownership and borrowing, structs and enums, error handling, modules, and testing. Later topics cover concurrency and async Rust, HTTP, PostgreSQL, configuration, observability, and deployment. The course maps track the sequence as lessons are added.

## Practice

Read the lesson, run its example, and implement the exercise in the lesson package. Run its practice tests when the exercise is ready. For lesson 01, the workspace test run checks the example and skips the four learner tests. Run those four tests explicitly from the repository root.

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
