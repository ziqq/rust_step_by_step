use std::process::Command;

#[test]
fn keeps_an_offline_draft() {
    let output = Command::new(env!("CARGO_BIN_EXE_lesson-03"))
        .output()
        .expect("run the lesson example");

    assert!(output.status.success());
    assert_eq!(output.stdout, b"Status: keep draft\n");
}
