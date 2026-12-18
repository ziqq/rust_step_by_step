# Rust Step by Step

[Русская карта курса](ru/COURSE.md)

Start with basic types and work toward building a Rust backend independently. Each lesson has a runnable example, one exercise, verification commands, and a completion criterion. Links lead to published lessons.

## Foundations

1. [Basic types and variables](lessons/01-data-types.md)
2. [Arithmetic, comparisons, and numeric conversions](lessons/02-numeric-operations.md)
3. [Boolean expressions and if](lessons/03-boolean-if.md)
4. [Loops and ranges](lessons/04-loops-ranges.md)
5. [Functions, parameters, and return values](lessons/05-functions.md)
6. [Tuples, arrays, and indexing](lessons/06-tuples-arrays.md)

Read a small program, choose types for its values, and explain its output before running it.

## Ownership and collections

7. [Ownership, moves, and Copy](lessons/07-ownership.md)
8. [Shared and mutable borrowing](lessons/08-borrowing.md)
9. [String, string slices, and UTF-8](lessons/09-strings-utf8.md)
10. [Vectors](lessons/10-vectors.md)
11. [Hash maps](lessons/11-hash-maps.md)

Explain when a value moves, borrow it when needed, and choose a collection for the task.

## Modeling, errors, and tests

12. Structs and methods
13. Enums and match
14. Optional values with Option
15. Recoverable errors with Result and ?
16. Modules, crates, and packages
17. Unit and integration tests
18. Closures
19. Iterators
20. Generic types and functions
21. Traits and bounds
22. Lifetime annotations

Model a small domain, handle errors, and verify both successful and failing cases with tests.

## I/O, concurrency, and async

23. Files and typed configuration
24. Threads and channels
25. Shared state with Arc and Mutex
26. Async functions, futures, and Tokio tasks
27. Timeouts, cancellation, and task shutdown

Run background work with an explicit owner, then test timeout, cancellation, and shutdown behavior.

## HTTP and PostgreSQL

28. HTTP requests, responses, and JSON with Serde
29. Routing, input validation, and error responses
30. Application state, tracing, and readiness
31. PostgreSQL schema and migrations
32. Queries, connection pools, and repository tests
33. Transactions and data invariants

Build a tested API with a real database and verify that concurrent requests preserve its invariants.

## Capstone and production

34. Authentication and conversation membership
35. Stable cursor pagination for message history
36. Idempotent message creation
37. Transactional outbox and event replay
38. WebSocket sessions and graceful shutdown
39. Backpressure and resource limits
40. Load tests, profiling, and measured optimization
41. Deployment, metrics, and incident diagnosis
42. Independent capstone from API contract to deployment

Ship a chat backend that checks membership, stores and paginates history, delivers events, and can be deployed and diagnosed under load.

## References and project walkthroughs

[Rust Book](https://doc.rust-lang.org/book/) · [Rust by Example](https://doc.rust-lang.org/rust-by-example/) · [Rustlings exercises](https://github.com/rust-lang/rustlings)

- The modules section uses the separation between a library and a CLI as a concrete example. [git-cliff workspace](https://github.com/orhun/git-cliff/blob/main/Cargo.toml)
- The HTTP section examines server startup and typed configuration. [rustypaste server](https://github.com/orhun/rustypaste/blob/master/src/main.rs) · [Configuration](https://github.com/orhun/rustypaste/blob/master/src/config.rs)
