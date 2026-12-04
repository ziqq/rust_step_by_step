use std::process::Command;

#[test]
#[ignore = "learner exercise"]
fn reports_fractional_share_and_insufficient_budget() {
    let output = Command::new(env!("CARGO_BIN_EXE_practice-02"))
        .output()
        .expect("run the ride report");

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Total: 17\nWhole per person: 4\nRemainder: 1\nShare: 4.25\nWithin limit: false\n"
    );
}
