fn main() {
    let summary: (char, [u32; 3]) = ('A', [3, 7, 0]);
    let (queue, counts) = summary;

    println!("Queue: {queue}");
    println!("Second bucket: {}", counts[1]);
}
