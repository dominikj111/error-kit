use error_kit::ResourceError;

#[test]
fn test_helper_functions_create_correct_error_types() {
    let io_err = ResourceError::io_error("test message");
    assert!(matches!(io_err, ResourceError::Io(_)));

    let filename_err = ResourceError::filename_error("test path");
    assert!(matches!(filename_err, ResourceError::Io(_)));
}
