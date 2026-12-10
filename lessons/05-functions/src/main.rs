fn main() {
    let seconds = minutes_to_seconds(2);
    println!("Wait: {seconds} seconds");
}

fn minutes_to_seconds(minutes: u32) -> u32 {
    minutes * 60
}
