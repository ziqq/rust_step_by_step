use std::process::Command;

#[test]
#[ignore = "learner exercise"]
fn reports_the_bucket_and_handles_out_of_bounds_indices() {
    for (index, counts, found, count) in [
        (0, [3, 7, 0], true, 3),
        (1, [3, 7, 0], true, 7),
        (2, [3, 7, 0], true, 0),
        (3, [3, 7, 0], false, 0),
        (1, [0, u32::MAX, 5], true, u32::MAX),
        (usize::MAX, [3, 7, 0], false, 0),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_practice-06"))
            .arg(index.to_string())
            .args(counts.map(|value| value.to_string()))
            .output()
            .expect("run the array lookup exercise");

        assert!(
            output.status.success(),
            "index {index}, counts {counts:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            format!("Found: {found}, messages: {count}\n"),
            "index {index}, counts {counts:?}"
        );
    }
}
