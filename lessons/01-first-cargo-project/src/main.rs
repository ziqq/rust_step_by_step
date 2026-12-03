fn main() {
    let local = true;
    let port = if local { 8080 } else { 80 };

    println!("Configured port: {port}");
}
