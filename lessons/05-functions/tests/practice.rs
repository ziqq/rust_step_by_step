use std::process::Command;

#[test]
#[ignore = "learner exercise"]
fn returns_the_delay_for_eligible_retry_attempts() {
    for (attempt, base_seconds, expected) in [
        (0, 5, 0),
        (1, 5, 5),
        (2, 5, 10),
        (3, 5, 15),
        (4, 5, 0),
        (2, 1, 2),
        (3, 60, 180),
        (u32::MAX, 5, 0),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_practice-05"))
            .args([attempt.to_string(), base_seconds.to_string()])
            .output()
            .expect("run the retry delay exercise");

        assert!(
            output.status.success(),
            "attempt {attempt}, base {base_seconds}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            format!("Retry delay: {expected}\n"),
            "attempt {attempt}, base {base_seconds}"
        );
    }
}
