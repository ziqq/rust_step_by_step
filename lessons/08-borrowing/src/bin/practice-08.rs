fn main() {
    let mut args = std::env::args().skip(1);
    let index = args
        .next()
        .expect("pass a bucket index")
        .parse()
        .expect("the index must fit in usize");
    let mut unread = [0; 3];
    for count in &mut unread {
        *count = args
            .next()
            .expect("pass three unread counts")
            .parse()
            .expect("each count must fit in u32");
    }

    let changed = mark_one_read(&mut unread, index);
    println!("Marked: {changed}");
    print_counts(&unread);
}

fn mark_one_read(unread: &mut [u32; 3], index: usize) -> bool {
    todo!("mark one message read at index {index} in {unread:?}")
}

fn print_counts(unread: &[u32; 3]) {
    println!("Unread: {}, {}, {}", unread[0], unread[1], unread[2]);
}
