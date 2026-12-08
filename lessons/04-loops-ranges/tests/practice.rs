use std::process::Command;

#[test]
#[ignore = "learner exercise"]
fn sums_even_numbers_through_the_limit() {
    for (limit, expected) in [
        (-100, 0),
        (-3, 0),
        (0, 0),
        (1, 0),
        (2, 2),
        (5, 6),
        (6, 12),
        (9, 20),
        (100, 2550),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_practice-04"))
            .arg(limit.to_string())
            .output()
            .expect("run the even sum");

        assert!(output.status.success(), "limit: {limit}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            format!("Even sum: {expected}\n"),
            "limit: {limit}"
        );
    }
}
