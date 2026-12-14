fn main() {
    let draft = String::from("Hello");
    let queue = 3_u32;
    let routed = route(draft, queue);

    println!("Routed draft: {routed}");
    println!("Queue in caller: {queue}");
}

fn route(draft: String, queue: u32) -> String {
    println!("Routing to queue {queue}");
    draft
}
