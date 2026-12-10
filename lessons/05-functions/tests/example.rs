use std::process::Command;

#[test]
fn example_prints_the_converted_delay() {
    let output = Command::new(env!("CARGO_BIN_EXE_lesson-05"))
        .output()
        .expect("run the functions example");

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Wait: 120 seconds\n"
    );
}
