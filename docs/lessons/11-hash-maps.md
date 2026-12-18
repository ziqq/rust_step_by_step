# Lesson 11 · Hash maps

[Читать по-русски](../ru/lessons/11-hash-maps.md) · [Course map](../COURSE.md)

## Goal

Use `HashMap<K, V>` to look up a value by key. For example, a chat ID can be the key and the latest message ID in that chat can be its value. All keys have type `K`, and all values have type `V`. Each key can have only one value.

## Example

The [runnable example](../../lessons/11-hash-maps/src/main.rs) stores room limits by name.

```rust
use std::collections::HashMap;

fn main() {
    let mut limits = HashMap::new();
    limits.insert("general", 100_u32);
    limits.insert("general", 120);
    limits.entry("general").or_insert(50);

    let support_limit = limits.entry("support").or_insert(20);
    *support_limit += 5;

    println!("General: {:?}", limits.get("general"));
    println!("Support: {:?}", limits.get("support"));
    println!("Random: {:?}", limits.get("random"));
}
```

Run from the repository root.

```sh
cargo run --quiet -p lesson-11 --bin lesson-11
```

Expected output.

```text
General: Some(120)
Support: Some(25)
Random: None
```

## Insert, look up, and update

- `HashMap::new()` creates an empty map. `insert(key, value)` adds a pair or replaces the value under the same key. In the example, `general` holds `120` after the second `insert`.

- `get(&key)` borrows the key for lookup. `Some(...)` means a value was found, and `None` means the key is absent. `get("general")` already receives a string slice, so it needs no extra `&`.

- `entry(key).or_insert(default)` inserts the default for a missing key and returns a mutable reference to the stored value. The existing `general` keeps `120`. The new `support` starts at `20`, and `*support_limit += 5` changes the number in the map.

## Common mistakes

- Check the existing value before calling `insert` when it matters. A later `insert` overwrites it even when the new value is lower.

- Use `get` for a key that may be missing. Indexing with a missing key panics.

- Set the order explicitly when output must be predictable. A `HashMap` visits keys in arbitrary order. In the exercise, the starter handles the sorting.

## Your practice

Open the [exercise file](../../lessons/11-hash-maps/src/bin/practice-11.rs). Replace `todo!` in `latest_by_chat(events: &[(u64, u64)]) -> HashMap<u64, u64>`. Each pair contains a chat ID and a message ID within that chat. On the command line, write each pair as `chat_id:message_id`.

1. Return the greatest message ID for each chat. Chats and messages can appear in any order.

2. A lower ID that arrives later must leave the higher ID in place. Repeated pairs leave the result unchanged.

3. Return an empty map for an empty input. The starter sorts rows by chat ID before printing them. Keep the `Latest:` output format.

### Check from the repository root

```sh
cargo run --quiet -p lesson-11 --bin practice-11 -- 7:12 3:9 7:5 3:14 7:12
cargo run --quiet -p lesson-11 --bin practice-11
cargo test -p lesson-11 --test practice -- --ignored
```

Expected output from the two runs, in order.

```text
Latest: [(3, 14), (7, 12)]
Latest: []
```

The lesson is complete when the test passes and you can explain where a chat gets its first value and why a later row with a lower ID leaves the stored value in place.

[Rust Book · Hash maps](https://doc.rust-lang.org/book/ch08-03-hash-maps.html)
