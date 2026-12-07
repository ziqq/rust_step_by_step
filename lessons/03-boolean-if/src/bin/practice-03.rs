fn main() {
    let paused = std::env::args().any(|arg| arg == "--paused");
    let low_stock = std::env::args().any(|arg| arg == "--low-stock");
    let expired_items = std::env::args().any(|arg| arg == "--expired-items");

    // Start the exercise here.
    println!("TODO: paused={paused}, low_stock={low_stock}, expired_items={expired_items}");
}
