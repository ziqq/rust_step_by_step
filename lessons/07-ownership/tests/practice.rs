use std::process::Command;

#[test]
#[ignore = "learner exercise"]
fn marks_only_nonempty_drafts_from_the_second_attempt() {
    for (attempt, text, expected) in [
        (0, "Hello", "Hello"),
        (1, "Hello", "Hello"),
        (2, "Hello", "Hello [retry]"),
        (3, "", ""),
        (1, "", ""),
        (u32::MAX, "Привет 🌍", "Привет 🌍 [retry]"),
        (2, "  draft ", "  draft  [retry]"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_practice-07"))
            .arg(attempt.to_string())
            .arg(text)
            .output()
            .expect("run the ownership exercise");

        assert!(
            output.status.success(),
            "attempt {attempt}, text {text:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            format!("Attempt: {attempt}\nDraft: {expected}\n"),
            "attempt {attempt}, text {text:?}"
        );
    }
}
