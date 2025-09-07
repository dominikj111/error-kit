use std::io::Error as IoError;
use std::io::ErrorKind;

use super::types::ResourceError;

impl ResourceError {
    /// Helper to create I/O errors with custom messages
    pub fn io_error(message: &str) -> Self {
        ResourceError::Io(IoError::new(ErrorKind::Other, message))
    }

    /// Helper for filename parsing errors
    pub fn filename_error(message: &str) -> Self {
        Self::io_error(message)
    }

    /// Helper for timestamp parsing errors
    pub fn timestamp_error(message: String) -> Self {
        ResourceError::Io(IoError::new(ErrorKind::Other, message))
    }
}
