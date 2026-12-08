fn main() {
    let limit: i32 = std::env::args()
        .nth(1)
        .expect("pass a limit")
        .parse()
        .expect("the limit must be an integer");

    // Start the exercise here.
    println!("TODO: sum the even numbers through {limit}");
}
