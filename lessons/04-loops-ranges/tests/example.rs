use std::process::Command;

#[test]
fn visits_all_pages_and_stops_the_countdown() {
    let output = Command::new(env!("CARGO_BIN_EXE_lesson-04"))
        .output()
        .expect("run the loops example");

    assert!(output.status.success());
    assert_eq!(
        output.stdout,
        b"Page: 1\nPage: 2\nPage: 3\nRemaining: 2\nRemaining: 1\n"
    );
}
