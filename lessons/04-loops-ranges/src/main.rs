fn main() {
    for page in 1..=3 {
        println!("Page: {page}");
    }

    let mut remaining = 2;
    while remaining > 0 {
        println!("Remaining: {remaining}");
        remaining -= 1;
    }
}
