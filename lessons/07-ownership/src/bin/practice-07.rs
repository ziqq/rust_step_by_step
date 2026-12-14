fn main() {
    let mut args = std::env::args().skip(1);
    let attempt = args
        .next()
        .expect("pass an attempt number")
        .parse()
        .expect("the attempt must fit in u32");
    let text = args.next().expect("pass the draft text");

    let prepared = prepare_retry(text, attempt);
    println!("Attempt: {attempt}");
    println!("Draft: {prepared}");
}

fn prepare_retry(text: String, attempt: u32) -> String {
    todo!("prepare draft {text:?} for attempt {attempt}")
}
