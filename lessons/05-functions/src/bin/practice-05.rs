fn main() {
    let mut args = std::env::args().skip(1);
    let attempt = args
        .next()
        .expect("pass an attempt number")
        .parse()
        .expect("the attempt must be a nonnegative integer");
    let base_seconds = args
        .next()
        .expect("pass the base delay in seconds")
        .parse()
        .expect("the base delay must be a nonnegative integer");

    let seconds = retry_delay(attempt, base_seconds);
    println!("Retry delay: {seconds}");
}

fn retry_delay(attempt: u32, base_seconds: u32) -> u32 {
    todo!("calculate the retry delay for attempt {attempt} and base {base_seconds}")
}
