use std::process::Command;

#[test]
fn appends_an_id_and_checks_vector_bounds() {
    let output = Command::new(env!("CARGO_BIN_EXE_lesson-10"))
        .output()
        .expect("run the vector example");

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "IDs: [101, 104, 107]\nLength: 3\nThird ID: Some(107)\nFourth ID: None\n"
    );
}
