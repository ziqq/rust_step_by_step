use std::process::Command;

#[test]
#[ignore = "learner exercise"]
fn keeps_the_highest_message_id_for_each_chat() {
    for (events, expected) in [
        (
            ["7:12", "3:9", "7:5", "3:14", "7:12"].as_slice(),
            "[(3, 14), (7, 12)]",
        ),
        (["7:12", "7:5"].as_slice(), "[(7, 12)]"),
        (["7:5", "7:12"].as_slice(), "[(7, 12)]"),
        (["8:4", "2:4", "8:4"].as_slice(), "[(2, 4), (8, 4)]"),
        ([].as_slice(), "[]"),
        (["0:0"].as_slice(), "[(0, 0)]"),
        (
            [
                "18446744073709551615:18446744073709551615",
                "18446744073709551615:0",
            ]
            .as_slice(),
            "[(18446744073709551615, 18446744073709551615)]",
        ),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_practice-11"))
            .args(events)
            .output()
            .expect("run the latest message exercise");

        assert!(
            output.status.success(),
            "events {events:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            format!("Latest: {expected}\n"),
            "events {events:?}"
        );
    }
}
