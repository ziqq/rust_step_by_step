fn main() {
    let mut args = std::env::args().skip(1);
    let index = args
        .next()
        .expect("pass a bucket index")
        .parse()
        .expect("the index must fit in usize");
    let mut counts = [0; 3];
    for count in &mut counts {
        *count = args
            .next()
            .expect("pass three message counts")
            .parse()
            .expect("each count must fit in u32");
    }

    let (found, count) = bucket_count(counts, index);
    println!("Found: {found}, messages: {count}");
}

fn bucket_count(counts: [u32; 3], index: usize) -> (bool, u32) {
    todo!("look up index {index} in {counts:?}")
}
