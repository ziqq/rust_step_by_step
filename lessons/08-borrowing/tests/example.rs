use std::process::Command;

#[test]
fn reads_the_same_array_before_and_after_a_mutable_borrow() {
    let output = Command::new(env!("CARGO_BIN_EXE_lesson-08"))
        .output()
        .expect("run the borrowing example");

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Before: 3\nAfter: 0\n"
    );
}
