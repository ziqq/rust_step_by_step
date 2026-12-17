fn main() {
    let mut ids = vec![101_u64, 104];
    ids.push(107);

    println!("IDs: {ids:?}");
    println!("Length: {}", ids.len());
    println!("Third ID: {:?}", ids.get(2));
    println!("Fourth ID: {:?}", ids.get(3));
}
