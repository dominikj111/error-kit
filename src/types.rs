use super::messages;

#[derive(Debug, thiserror::Error)]
pub enum ResourceError {
    #[error("{}", messages::CACHE_LOCK_ERROR)]
    CacheLock,

    #[error("{prefix}: {detail}", prefix = messages::SERIALIZATION_ERROR_PREFIX, detail = .0)]
    Serialization(&'static str),

    #[error("{prefix}: {detail}", prefix = messages::DESERIALIZATION_ERROR_PREFIX, detail = .0)]
    Deserialization(&'static str),

    #[error("{prefix}: {detail}", prefix = messages::IO_ERROR_PREFIX, detail = .0)]
    Io(#[from] std::io::Error),

    #[error("{prefix}: {detail}", prefix = messages::UNSUPPORTED_FILE_TYPE_PREFIX, detail = .0)]
    UnsupportedFileType(&'static str),

    #[error("{}", messages::DATA_NOT_FOUND)]
    FreshingData,

    #[error("{}", messages::STALE_INTERNAL_NONE)]
    StaleInternalNone,

    #[error("{}", messages::TIMEOUT_EXCEEDED)]
    Timeout,
}
