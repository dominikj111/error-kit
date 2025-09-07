use error_kit::{messages, ResourceError};

#[test]
fn test_error_display_uses_constants() {
    let timeout_err = ResourceError::Timeout;
    assert_eq!(timeout_err.to_string(), messages::TIMEOUT_EXCEEDED);

    let cache_err = ResourceError::CacheLock;
    assert_eq!(cache_err.to_string(), messages::CACHE_LOCK_ERROR);
}

#[test]
fn test_error_variants_are_constructible() {
    // Ensure all variants can be created
    let _serialization = ResourceError::Serialization("JSON");
    let _deserialization = ResourceError::Deserialization("YAML");
    let _unsupported = ResourceError::UnsupportedFileType("XML");
}
