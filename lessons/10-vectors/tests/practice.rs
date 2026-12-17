use std::process::Command;

#[test]
#[ignore = "learner exercise"]
fn collects_the_first_eligible_ids_up_to_the_page_limit() {
    for (after, limit, ids, expected) in [
        (104, 2, [101, 104, 107, 112, 120].as_slice(), "[107, 112]"),
        (104, 0, [101, 104, 107].as_slice(), "[]"),
        (104, 3, [].as_slice(), "[]"),
        (104, 3, [101, 104].as_slice(), "[]"),
        (104, 3, [101, 107, 112].as_slice(), "[107, 112]"),
        (0, 1, [1, 9].as_slice(), "[1]"),
        (
            u64::MAX - 1,
            usize::MAX,
            [u64::MAX - 1, u64::MAX].as_slice(),
            "[18446744073709551615]",
        ),
        (u64::MAX, 1, [u64::MAX].as_slice(), "[]"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_practice-10"))
            .arg(after.to_string())
            .arg(limit.to_string())
            .args(ids.iter().map(u64::to_string))
            .output()
            .expect("run the page collection exercise");

        assert!(
            output.status.success(),
            "after {after}, limit {limit}, ids {ids:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            format!("Page: {expected}\n"),
            "after {after}, limit {limit}, ids {ids:?}"
        );
    }
}
