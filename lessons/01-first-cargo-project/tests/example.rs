use std::process::Command;

#[test]
fn prints_the_configured_local_port() {
    let output = Command::new(env!("CARGO_BIN_EXE_lesson-01"))
        .output()
        .expect("run the lesson example");

    assert!(output.status.success());
    assert_eq!(output.stdout, b"Configured port: 8080\n");
}
