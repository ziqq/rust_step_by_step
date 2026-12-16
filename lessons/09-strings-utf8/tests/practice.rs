use std::process::Command;

#[test]
#[ignore = "learner exercise"]
fn returns_a_utf8_prefix_up_to_the_scalar_limit() {
    for (limit, text, expected) in [
        (0, "abc", ""),
        (2, "abc", "ab"),
        (3, "Привет", "При"),
        (2, "A🌍B", "A🌍"),
        (2, "Я🙂", "Я🙂"),
        (usize::MAX, "Я🙂", "Я🙂"),
        (3, "", ""),
        (1, "e\u{0301}x", "e"),
        (3, "  Z🙂", "  Z"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_practice-09"))
            .arg(limit.to_string())
            .arg(text)
            .output()
            .expect("run the UTF-8 preview exercise");

        assert!(
            output.status.success(),
            "limit {limit}, text {text:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            format!("Preview: {expected}\n"),
            "limit {limit}, text {text:?}"
        );
    }
}
