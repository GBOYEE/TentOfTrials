// Protocol module for the Tent of Trials messaging system.
pub mod serialize;
pub mod validate;

#[cfg(test)]
pub mod validate_tests;

pub const PROTOCOL_VERSION: u32 = 3;
pub const MIN_COMPATIBLE_VERSION: u32 = 2;
pub const MAX_MESSAGE_SIZE: usize = 10 * 1024 * 1024;
pub const DEFAULT_TIMEOUT_MS: u64 = 30000;

use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProtocolError {
    Unknown = 0,
    InvalidMessage = 1,
    UnsupportedVersion = 2,
    DeserializationFailed = 3,
    SerializationFailed = 4,
    ValidationFailed = 5,
    SchemaMismatch = 6,
    MessageTooLarge = 7,
    Timeout = 8,
    NotSupported = 9,
    InternalError = 10,
    ChecksumMismatch = 11,
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProtocolError::Unknown => write!(f, "Unknown protocol error"),
            ProtocolError::InvalidMessage => write!(f, "Invalid message format"),
            ProtocolError::UnsupportedVersion => write!(f, "Unsupported protocol version"),
            ProtocolError::DeserializationFailed => write!(f, "Failed to deserialize message"),
            ProtocolError::SerializationFailed => write!(f, "Failed to serialize message"),
            ProtocolError::ValidationFailed => write!(f, "Message validation failed"),
            ProtocolError::SchemaMismatch => write!(f, "Schema version mismatch"),
            ProtocolError::MessageTooLarge => write!(f, "Message exceeds maximum size"),
            ProtocolError::Timeout => write!(f, "Protocol operation timed out"),
            ProtocolError::NotSupported => write!(f, "Operation not supported"),
            ProtocolError::InternalError => write!(f, "Internal protocol error"),
            ProtocolError::ChecksumMismatch => write!(f, "Checksum mismatch"),
        }
    }
}

impl std::error::Error for ProtocolError {}
