fn main() {
    let mut unread = [3, 7, 0];
    println!("Before: {}", first_count(&unread));

    clear_first(&mut unread);
    println!("After: {}", first_count(&unread));
}

fn first_count(unread: &[u32; 3]) -> u32 {
    unread[0]
}

fn clear_first(unread: &mut [u32; 3]) {
    unread[0] = 0;
}
