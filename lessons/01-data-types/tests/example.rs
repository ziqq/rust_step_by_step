use std::process::Command;

#[test]
fn prints_four_values() {
    let output = Command::new(env!("CARGO_BIN_EXE_lesson-01"))
        .output()
        .expect("run the lesson example");

    assert!(output.status.success());
    assert_eq!(
        output.stdout,
        b"Temperature: -3\nDistance: 2.5\nRaining: true\nGrade: A\n"
    );
}
