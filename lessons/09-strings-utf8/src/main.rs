fn main() {
    let mut message = String::from("Hi");
    message.push_str(" 🌍");
    let text = message.as_str();

    println!("Bytes: {}", text.len());
    println!("Scalar values: {}", text.chars().count());
    println!("Prefix: {}", &text[..2]);
}
