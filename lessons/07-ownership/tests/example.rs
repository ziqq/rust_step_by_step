use std::process::Command;

#[test]
fn returns_the_owned_draft_and_reuses_the_queue_number() {
    let output = Command::new(env!("CARGO_BIN_EXE_lesson-07"))
        .output()
        .expect("run the ownership example");

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "Routing to queue 3\nRouted draft: Hello\nQueue in caller: 3\n"
    );
}
