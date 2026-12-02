use super::*;

#[test]
fn worker_source_limit_rejects_oversized_input_before_creating_a_file() {
    let error = SourceFile::new(&"x".repeat(MAX_SOURCE + 1)).err().unwrap();
    assert_eq!(error, "legacy addon worker source exceeds limit");
}

#[test]
fn source_errors_keep_their_io_cause_and_path_creation_is_exclusive() {
    let source = SourceFile::new("module.exports = 42;").unwrap();
    let failure = source_file(source.path()).unwrap_err();
    assert_eq!(failure.kind(), io::ErrorKind::AlreadyExists);
    let message = error(failure);
    assert!(message.starts_with("legacy addon worker source: "));
    assert!(message.contains("exist"), "{message}");
    assert_eq!(
        std::fs::read_to_string(source.path()).unwrap(),
        "module.exports = 42;"
    );
}
