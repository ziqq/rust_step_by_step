use std::process::Command;

#[test]
#[ignore = "learner exercise"]
fn reports_stock_status_for_all_flags() {
    let cases: &[(&[&str], &str)] = &[
        (&[], "ready"),
        (&["--low-stock"], "inspect"),
        (&["--expired-items"], "inspect"),
        (&["--low-stock", "--expired-items"], "inspect"),
        (&["--paused"], "paused"),
        (&["--paused", "--low-stock"], "paused"),
        (&["--paused", "--expired-items"], "paused"),
        (&["--paused", "--low-stock", "--expired-items"], "paused"),
    ];

    for (flags, status) in cases {
        let output = Command::new(env!("CARGO_BIN_EXE_practice-03"))
            .args(*flags)
            .output()
            .expect("run the stock check");

        assert!(output.status.success(), "flags: {flags:?}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            format!("Status: {status}\n"),
            "flags: {flags:?}"
        );
    }
}
