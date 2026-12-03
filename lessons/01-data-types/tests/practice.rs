use std::process::Command;

#[test]
#[ignore = "learner exercise"]
fn prints_the_parking_garage_report() {
    let output = Command::new(env!("CARGO_BIN_EXE_practice"))
        .output()
        .expect("run the parking garage report");

    assert!(output.status.success());
    assert_eq!(
        output.stdout,
        "Floor: -2\nDistance (km): 1.5\nOpen: false\nZone: Б\n".as_bytes()
    );
}
