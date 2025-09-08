use error_kit::{messages, CommonError};

#[test]
fn test_error_display_uses_constants() {
    let timeout_err = CommonError::Timeout;
    assert_eq!(timeout_err.to_string(), messages::TIMEOUT_EXCEEDED);

    let cache_err = CommonError::CacheLock;
    assert_eq!(cache_err.to_string(), messages::CACHE_LOCK_ERROR);

    let freshing_data_err = CommonError::FreshingData;
    assert_eq!(freshing_data_err.to_string(), messages::DATA_NOT_FOUND);

    let stale_err = CommonError::StaleInternalNone;
    assert_eq!(stale_err.to_string(), messages::STALE_INTERNAL_NONE);
}

#[test]
fn test_parameterized_error_display() {
    let serialization_err = CommonError::Serialization("JSON");
    assert!(serialization_err
        .to_string()
        .contains(messages::SERIALIZATION_ERROR_PREFIX));
    assert!(serialization_err.to_string().contains("JSON"));

    let deserialization_err = CommonError::Deserialization("YAML");
    assert!(deserialization_err
        .to_string()
        .contains(messages::DESERIALIZATION_ERROR_PREFIX));
    assert!(deserialization_err.to_string().contains("YAML"));

    let unsupported_err = CommonError::UnsupportedFileType("XML");
    assert!(unsupported_err
        .to_string()
        .contains(messages::UNSUPPORTED_FILE_TYPE_PREFIX));
    assert!(unsupported_err.to_string().contains("XML"));
}

#[test]
fn test_error_variants_are_constructible() {
    // Ensure all variants can be created
    let _cache_lock = CommonError::CacheLock;
    let _serialization = CommonError::Serialization("JSON");
    let _deserialization = CommonError::Deserialization("YAML");
    let _unsupported = CommonError::UnsupportedFileType("XML");
    let _freshing_data = CommonError::FreshingData;
    let _stale_internal = CommonError::StaleInternalNone;
    let _timeout = CommonError::Timeout;
}
