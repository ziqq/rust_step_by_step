use std::process::Command;

#[test]
fn replaces_a_limit_and_looks_up_existing_and_missing_rooms() {
    let output = Command::new(env!("CARGO_BIN_EXE_lesson-11"))
        .output()
        .expect("run the hash map example");

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "General: Some(120)\nSupport: Some(25)\nRandom: None\n"
    );
}
