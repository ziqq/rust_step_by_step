use std::process::Command;

#[test]
fn counts_utf8_bytes_and_scalar_values() {
    let output = Command::new(env!("CARGO_BIN_EXE_lesson-09"))
        .output()
        .expect("run the UTF-8 example");

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Bytes: 7\nScalar values: 4\nPrefix: Hi\n"
    );
}
