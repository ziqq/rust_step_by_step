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
