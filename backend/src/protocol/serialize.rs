// Minimal serialize module for test compilation
use std::collections::HashMap;
use serde_json;
use super::ProtocolError;
use super::MAX_MESSAGE_SIZE;
use std::sync::OnceLock;
use log;

#[derive(Debug, Clone)]
pub struct Schema {
    pub required_fields: Vec<String>,
}

pub struct SchemaValidator {
    schemas: HashMap<(u16, u32), Schema>,
}

impl SchemaValidator {
    pub fn new() -> Self {
        Self {
            schemas: HashMap::new(),
        }
    }

    pub fn validate(&self, message_type: u16, version: u32, payload: &[u8]) -> Result<(), ProtocolError> {
        let schema_key = (message_type, version);
        let schema = self.schemas.get(&schema_key)
            .ok_or(ProtocolError::SchemaMismatch)?;

        let value: serde_json::Value = serde_json::from_slice(payload)
            .map_err(|_| ProtocolError::DeserializationFailed)?;

        let obj = value.as_object().ok_or(ProtocolError::ValidationFailed)?;

        for field_name in &schema.required_fields {
            if !obj.contains_key(field_name) {
                log::warn!(
                    "Missing required field '{}' for message type 0x{:04X} v{}",
                    field_name, message_type, version
                );
                return Err(ProtocolError::ValidationFailed);
            }
        }

        Ok(())
    }
}

pub struct Serializer {
    format: EncodingFormat,
    pretty: bool,
}

#[derive(Debug, Clone, Copy)]
pub enum EncodingFormat {
    Json,
}

impl Serializer {
    pub fn new(format: EncodingFormat) -> Self {
        Self { format, pretty: false }
    }

    pub fn serialize<T: serde::Serialize>(&self, value: &T) -> Result<Vec<u8>, ProtocolError> {
        let bytes = match self.format {
            EncodingFormat::Json => {
                serde_json::to_vec(value).map_err(|e| {
                    log::error!("JSON serialization error: {}", e);
                    ProtocolError::SerializationFailed
                })?
            }
        };
        Ok(bytes)
    }

    pub fn deserialize<'de, T: serde::Deserialize<'de>>(&self, bytes: &'de [u8]) -> Result<T, ProtocolError> {
        if bytes.len() > MAX_MESSAGE_SIZE {
            return Err(ProtocolError::MessageTooLarge);
        }
        match self.format {
            EncodingFormat::Json => serde_json::from_slice(bytes).map_err(|e| {
                log::error!("JSON deserialization error: {}", e);
                ProtocolError::DeserializationFailed
            }),
        }
    }
}

static DEFAULT_SERIALIZER: OnceLock<Serializer> = OnceLock::new();

pub fn default_serializer() -> &'static Serializer {
    DEFAULT_SERIALIZER.get_or_init(|| Serializer::new(EncodingFormat::Json))
}
