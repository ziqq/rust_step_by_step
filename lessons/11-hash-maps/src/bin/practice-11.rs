use std::collections::HashMap;

fn main() {
    let mut events = Vec::new();
    for arg in std::env::args().skip(1) {
        let (chat, message) = arg.split_once(':').expect("pass chat_id:message_id");
        let chat_id = chat.parse().expect("the chat ID must fit in u64");
        let message_id = message.parse().expect("the message ID must fit in u64");
        events.push((chat_id, message_id));
    }

    let mut rows: Vec<_> = latest_by_chat(&events).into_iter().collect();
    rows.sort_unstable();
    println!("Latest: {rows:?}");
}

fn latest_by_chat(events: &[(u64, u64)]) -> HashMap<u64, u64> {
    todo!("find the highest message ID per chat in {events:?}")
}
