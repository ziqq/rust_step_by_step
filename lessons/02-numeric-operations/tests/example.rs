use std::process::Command;

#[test]
fn prints_page_totals_and_average() {
    let output = Command::new(env!("CARGO_BIN_EXE_lesson-02"))
        .output()
        .expect("run the lesson example");

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Total: 7\nWhole part: 3\nRemainder: 1\nAverage: 3.5\nFirst page is larger: true\n"
    );
}
