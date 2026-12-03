use lesson_01::readiness_message;

#[test]
#[ignore = "learner exercise"]
fn reports_a_ready_service() {
    assert_eq!(readiness_message("api", true), "api: ready");
}

#[test]
#[ignore = "learner exercise"]
fn reports_a_service_that_is_not_ready() {
    assert_eq!(readiness_message("worker", false), "worker: not ready");
}

#[test]
#[ignore = "learner exercise"]
fn trims_surrounding_whitespace() {
    assert_eq!(readiness_message("  chat-api\t", true), "chat-api: ready");
}

#[test]
#[ignore = "learner exercise"]
fn rejects_empty_and_whitespace_only_names() {
    assert_eq!(readiness_message("", true), "invalid service name");
    assert_eq!(readiness_message(" \t\n", false), "invalid service name");
}
