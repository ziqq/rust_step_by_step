use std::process::Command;

#[test]
#[ignore = "learner exercise"]
fn marks_only_existing_unread_messages_and_keeps_other_counts() {
    for (index, unread, marked, expected) in [
        (0, [3, 7, 0], true, [2, 7, 0]),
        (1, [3, 1, 0], true, [3, 0, 0]),
        (2, [3, 7, 5], true, [3, 7, 4]),
        (2, [3, 7, 0], false, [3, 7, 0]),
        (3, [3, 1, 0], false, [3, 1, 0]),
        (usize::MAX, [5, 4, 3], false, [5, 4, 3]),
        (1, [0, u32::MAX, 5], true, [0, u32::MAX - 1, 5]),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_practice-08"))
            .arg(index.to_string())
            .args(unread.map(|count| count.to_string()))
            .output()
            .expect("run the borrowing exercise");

        let [first, second, third] = expected;
        assert!(
            output.status.success(),
            "index {index}, unread {unread:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            format!("Marked: {marked}\nUnread: {first}, {second}, {third}\n"),
            "index {index}, unread {unread:?}"
        );
    }
}
