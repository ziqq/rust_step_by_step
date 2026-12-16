fn main() {
    let mut args = std::env::args().skip(1);
    let limit = args
        .next()
        .expect("pass a preview limit")
        .parse()
        .expect("the limit must fit in usize");
    let message = args.next().expect("pass the message text");

    let excerpt = preview(&message, limit);
    println!("Preview: {excerpt}");
}

fn preview(text: &str, limit: usize) -> &str {
    todo!("preview {text:?} with limit {limit}")
}
