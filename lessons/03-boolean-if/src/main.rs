fn main() {
    let has_draft = true;
    let is_online = false;
    let sending_paused = false;
    let can_send = has_draft && is_online && !sending_paused;

    let status = if can_send {
        "send"
    } else if has_draft {
        "keep draft"
    } else {
        "nothing to send"
    };

    println!("Status: {status}");
}
