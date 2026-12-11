use std::process::Command;

#[test]
fn destructures_the_queue_and_reads_the_second_bucket() {
    let output = Command::new(env!("CARGO_BIN_EXE_lesson-06"))
        .output()
        .expect("run the tuples and arrays example");

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Queue: A\nSecond bucket: 7\n"
    );
}
