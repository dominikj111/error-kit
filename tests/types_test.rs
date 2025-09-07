use error_kit::{messages, CommonError};

#[test]
fn test_error_display_uses_constants() {
    let timeout_err = CommonError::Timeout;
    assert_eq!(timeout_err.to_string(), messages::TIMEOUT_EXCEEDED);

    let cache_err = CommonError::CacheLock;
    assert_eq!(cache_err.to_string(), messages::CACHE_LOCK_ERROR);
}

#[test]
fn test_error_variants_are_constructible() {
    // Ensure all variants can be created
    let _serialization = CommonError::Serialization("JSON");
    let _deserialization = CommonError::Deserialization("YAML");
    let _unsupported = CommonError::UnsupportedFileType("XML");
}
