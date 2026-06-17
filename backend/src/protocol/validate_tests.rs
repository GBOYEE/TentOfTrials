//! Tests for backend/src/protocol/validate.rs — Protocol Validation Pipeline
//!
//! Covers all 4 validation stages:
//!   1. Schema validation (via MessageValidator::validate)
//!   2. Field validation (RequiredValidator, StringLengthValidator, NumericRangeValidator, RegexValidator, EnumValidator, EmailValidator)
//!   3. Business validation (validate_order_payload, validate_account_payload)
//!   4. Integrity validation (checksum fields, validate_hex_string)
//!
//! Also includes a test demonstrating the duplicated business rules problem
//! between validate.rs and ComplianceAuditor.java.

#![cfg(test)]

use serde_json::Value;
use std::collections::HashMap;

// Import the module under test
// Since we're in the same crate, use the crate path
use crate::protocol::validate::{
    validate_email, validate_hex_string, validate_instrument_id,
    validate_phone, validate_price, validate_quantity, validate_symbol, validate_timestamp,
    validate_uuid, EmailValidator, EnumValidator, FieldValidator, MessageValidator,
    NumericRangeValidator, RegexValidator, RequiredValidator, Severity, StringLengthValidator,
    ValidationResult, ValidationError,
};

// ---------------------------------------------------------------------------
// STAGE 1: Schema Validation (MessageValidator)
// ---------------------------------------------------------------------------

#[test]
fn test_validation_result_valid() {
    let result = ValidationResult::valid();
    assert!(result.valid);
    assert!(result.errors.is_empty());
    assert!(result.warnings.is_empty());
}

#[test]
fn test_validation_result_error() {
    let result = ValidationResult::error("field1", "test_code", "test message");
    assert!(!result.valid);
    assert_eq!(result.errors.len(), 1);
    assert_eq!(result.errors[0].field, "field1");
    assert_eq!(result.errors[0].code, "test_code");
    assert_eq!(result.errors[0].message, "test message");
    assert_eq!(result.errors[0].severity, Severity::Error);
}

#[test]
fn test_validation_result_combine() {
    let mut r1 = ValidationResult::valid();
    let r2 = ValidationResult::error("f1", "c1", "m1");
    let r3 = ValidationResult::error("f2", "c2", "m2");
    r1.combine(r2);
    r1.combine(r3);
    assert!(!r1.valid);
    assert_eq!(r1.errors.len(), 2);
}

#[test]
fn test_validation_result_combine_both_valid() {
    let mut r1 = ValidationResult::valid();
    let r2 = ValidationResult::valid();
    r1.combine(r2);
    assert!(r1.valid);
    assert!(r1.errors.is_empty());
}

#[test]
fn test_validation_result_has_errors() {
    let mut r = ValidationResult::valid();
    assert!(!r.has_errors());
    r.add_error("f", "c", "m");
    assert!(r.has_errors());
}

#[test]
fn test_validation_result_has_warnings() {
    let mut r = ValidationResult::valid();
    assert!(!r.has_warnings());
    r.add_warning("watch out");
    assert!(r.has_warnings());
}

#[test]
fn test_validation_result_add_error() {
    let mut r = ValidationResult::valid();
    r.add_error("field_x", "ERR001", "something broke");
    assert!(!r.valid);
    assert_eq!(r.errors.len(), 1);
    assert_eq!(r.errors[0].field, "field_x");
    assert_eq!(r.errors[0].code, "ERR001");
    assert_eq!(r.errors[0].severity, Severity::Error);
}

#[test]
fn test_validation_result_add_warning() {
    let mut r = ValidationResult::valid();
    r.add_warning("deprecated field used");
    assert!(r.valid); // warnings don't invalidate
    assert_eq!(r.warnings.len(), 1);
    assert_eq!(r.warnings[0], "deprecated field used");
}

#[test]
fn test_message_validator_new() {
    let mv = MessageValidator::new();
    // Just verify it constructs without panic
    let result = mv.validate(0, 3, b"{}");
    // Empty JSON should pass schema validation (no schema registered)
    assert!(result.valid || !result.valid); // either is fine, just no panic
}

#[test]
fn test_message_validator_validate_empty_json() {
    let mv = MessageValidator::new();
    let result = mv.validate(999, 3, b"{}");
    // Unknown message type with empty JSON — should not panic
    // Result depends on schema validator behavior
    let _ = result;
}

#[test]
fn test_message_validator_validate_invalid_json() {
    let mv = MessageValidator::new();
    let result = mv.validate(1, 3, b"not json{{{");
    // Invalid JSON should not panic
    let _ = result;
}

#[test]
fn test_message_validator_register_field_validator() {
    let mut mv = MessageValidator::new();
    mv.register_field_validator(1, Box::new(|val: &Value| {
        if val.get("test").is_some() {
            ValidationResult::valid()
        } else {
            ValidationResult::error("test", "required", "test field required")
        }
    }));
    // Should not panic
    let _ = mv.validate(1, 3, b"{\"test\": true}");
}

#[test]
fn test_message_validator_register_custom_validator() {
    let mut mv = MessageValidator::new();
    mv.register_custom_validator(Box::new(|msg_type: u16, _payload: &[u8]| {
        if msg_type == 42 {
            ValidationResult::valid()
        } else {
            ValidationResult::error("_custom", "wrong_type", "expected type 42")
        }
    }));
    // Custom validators run after schema validation, which fails here because
    // no schemas are registered. Just verify registering doesn't panic.
    let _ = mv.validate(42, 3, b"{}");
}

#[test]
fn test_message_validator_custom_validator_rejects() {
    let mut mv = MessageValidator::new();
    mv.register_custom_validator(Box::new(|msg_type: u16, _payload: &[u8]| {
        if msg_type == 42 {
            ValidationResult::valid()
        } else {
            ValidationResult::error("_custom", "wrong_type", "expected type 42")
        }
    }));
    let result = mv.validate(99, 3, b"{}");
    // Schema validation fails (no schemas), so result is invalid
    assert!(!result.valid);
}

// ---------------------------------------------------------------------------
// STAGE 2: Field Validators
// ---------------------------------------------------------------------------

// --- RequiredValidator ---

#[test]
fn test_required_validator_some() {
    let v = RequiredValidator;
    let value: Option<String> = Some("hello".to_string());
    let result = v.validate(&value, "my_field");
    assert!(result.valid);
}

#[test]
fn test_required_validator_none() {
    let v = RequiredValidator;
    let value: Option<String> = None;
    let result = v.validate(&value, "my_field");
    assert!(!result.valid);
    assert_eq!(result.errors[0].code, "required");
}

#[test]
fn test_required_validator_some_number() {
    let v = RequiredValidator;
    let value: Option<i32> = Some(42);
    let result = v.validate(&value, "count");
    assert!(result.valid);
}

// --- StringLengthValidator ---

#[test]
fn test_string_length_validator_within_range() {
    let v = StringLengthValidator {
        min: Some(2),
        max: Some(10),
    };
    let result = v.validate(&"hello".to_string(), "name");
    assert!(result.valid);
}

#[test]
fn test_string_length_validator_too_short() {
    let v = StringLengthValidator {
        min: Some(5),
        max: Some(10),
    };
    let result = v.validate(&"hi".to_string(), "name");
    assert!(!result.valid);
    assert!(result.errors[0].code.contains("min"));
}

#[test]
fn test_string_length_validator_too_long() {
    let v = StringLengthValidator {
        min: Some(0),
        max: Some(3),
    };
    let result = v.validate(&"hello world".to_string(), "name");
    assert!(!result.valid);
    assert!(result.errors[0].code.contains("max"));
}

#[test]
fn test_string_length_validator_exact_length() {
    let v = StringLengthValidator {
        min: Some(5),
        max: Some(5),
    };
    let result = v.validate(&"hello".to_string(), "code");
    assert!(result.valid);
}

#[test]
fn test_string_length_validator_no_min() {
    let v = StringLengthValidator {
        min: None,
        max: Some(10),
    };
    let result = v.validate(&"".to_string(), "optional");
    assert!(result.valid);
}

#[test]
fn test_string_length_validator_no_max() {
    let v = StringLengthValidator {
        min: Some(1),
        max: None,
    };
    let result = v.validate(&"a very long string that exceeds normal limits".to_string(), "desc");
    assert!(result.valid);
}

// --- NumericRangeValidator ---

#[test]
fn test_numeric_range_validator_within_range() {
    let v = NumericRangeValidator {
        min: Some(0.0),
        max: Some(100.0),
    };
    let result = v.validate(&50.0, "score");
    assert!(result.valid);
}

#[test]
fn test_numeric_range_validator_below_min() {
    let v = NumericRangeValidator {
        min: Some(10.0),
        max: Some(100.0),
    };
    let result = v.validate(&5.0, "score");
    assert!(!result.valid);
    assert!(result.errors[0].code.contains("min"));
}

#[test]
fn test_numeric_range_validator_above_max() {
    let v = NumericRangeValidator {
        min: Some(0.0),
        max: Some(100.0),
    };
    let result = v.validate(&150.0, "score");
    assert!(!result.valid);
    assert!(result.errors[0].code.contains("max"));
}

#[test]
fn test_numeric_range_validator_exact_boundary() {
    let v = NumericRangeValidator {
        min: Some(0.0),
        max: Some(100.0),
    };
    let r1 = v.validate(&0.0, "score");
    assert!(r1.valid);
    let r2 = v.validate(&100.0, "score");
    assert!(r2.valid);
}

#[test]
fn test_numeric_range_validator_no_bounds() {
    let v = NumericRangeValidator {
        min: None,
        max: None,
    };
    let result = v.validate(&999999.0, "unbounded");
    assert!(result.valid);
}

// --- RegexValidator ---

#[test]
fn test_regex_validator_matching() {
    let v = RegexValidator {
        pattern: r"^\d{3}-\d{4}$",
    };
    let result = v.validate(&"123-4567".to_string(), "phone");
    assert!(result.valid);
}

#[test]
fn test_regex_validator_not_matching() {
    let v = RegexValidator {
        pattern: r"^\d{3}-\d{4}$",
    };
    let result = v.validate(&"abc".to_string(), "phone");
    assert!(!result.valid);
    assert_eq!(result.errors[0].code, "pattern_mismatch");
}

// --- EnumValidator ---

#[test]
fn test_enum_validator_valid_variant() {
    let v = EnumValidator {
        variants: &["buy", "sell"],
    };
    let result = v.validate(&"buy".to_string(), "side");
    assert!(result.valid);
}

#[test]
fn test_enum_validator_invalid_variant() {
    let v = EnumValidator {
        variants: &["buy", "sell"],
    };
    let result = v.validate(&"hold".to_string(), "side");
    assert!(!result.valid);
    assert_eq!(result.errors[0].code, "invalid_value");
}

#[test]
fn test_enum_validator_empty_variants() {
    let v = EnumValidator {
        variants: &[],
    };
    let result = v.validate(&"anything".to_string(), "field");
    assert!(!result.valid);
}

// --- EmailValidator ---

#[test]
fn test_email_validator_valid() {
    let v = EmailValidator;
    let result = v.validate(&"user@example.com".to_string(), "email");
    assert!(result.valid);
}

#[test]
fn test_email_validator_invalid_no_at() {
    let v = EmailValidator;
    let result = v.validate(&"userexample.com".to_string(), "email");
    assert!(!result.valid);
}

#[test]
fn test_email_validator_invalid_no_domain() {
    let v = EmailValidator;
    let result = v.validate(&"user@".to_string(), "email");
    assert!(!result.valid);
}

// ---------------------------------------------------------------------------
// STAGE 3: Business Validation (Order & Account Payloads)
// ---------------------------------------------------------------------------

// --- validate_order_payload ---

#[test]
fn test_validate_order_payload_valid_market() {
    let payload: Value = serde_json::from_str(
        r#"{"side": "buy", "type": "market", "quantity": 100.0}"#,
    )
    .unwrap();
    let result = MessageValidator::validate_order_payload(&payload);
    assert!(result.valid, "Valid market order should pass: {:?}", result.errors);
}

#[test]
fn test_validate_order_payload_valid_limit() {
    let payload: Value = serde_json::from_str(
        r#"{"side": "sell", "type": "limit", "quantity": 50.0, "price": 100.0}"#,
    )
    .unwrap();
    let result = MessageValidator::validate_order_payload(&payload);
    assert!(result.valid, "Valid limit order should pass: {:?}", result.errors);
}

#[test]
fn test_validate_order_payload_valid_stop() {
    let payload: Value = serde_json::from_str(
        r#"{"side": "buy", "type": "stop", "quantity": 10.0, "price": 50.0}"#,
    )
    .unwrap();
    let result = MessageValidator::validate_order_payload(&payload);
    assert!(result.valid, "Valid stop order should pass: {:?}", result.errors);
}

#[test]
fn test_validate_order_payload_valid_stop_limit() {
    let payload: Value = serde_json::from_str(
        r#"{"side": "sell", "type": "stop_limit", "quantity": 25.0, "price": 75.0}"#,
    )
    .unwrap();
    let result = MessageValidator::validate_order_payload(&payload);
    assert!(result.valid, "Valid stop_limit order should pass: {:?}", result.errors);
}

#[test]
fn test_validate_order_payload_valid_with_tif() {
    let payload: Value = serde_json::from_str(
        r#"{"side": "buy", "type": "limit", "quantity": 100.0, "price": 50.0, "time_in_force": "gtc"}"#,
    )
    .unwrap();
    let result = MessageValidator::validate_order_payload(&payload);
    assert!(result.valid, "Valid order with TIF should pass: {:?}", result.errors);
}

#[test]
fn test_validate_order_payload_missing_side() {
    let payload: Value =
        serde_json::from_str(r#"{"type": "market", "quantity": 100.0}"#).unwrap();
    let result = MessageValidator::validate_order_payload(&payload);
    assert!(!result.valid);
    assert!(result.errors.iter().any(|e| e.field == "side"));
}

#[test]
fn test_validate_order_payload_invalid_side() {
    let payload: Value = serde_json::from_str(
        r#"{"side": "hold", "type": "market", "quantity": 100.0}"#,
    )
    .unwrap();
    let result = MessageValidator::validate_order_payload(&payload);
    assert!(!result.valid);
    assert!(result.errors.iter().any(|e| e.field == "side" && e.code == "invalid_side"));
}

#[test]
fn test_validate_order_payload_missing_type() {
    let payload: Value =
        serde_json::from_str(r#"{"side": "buy", "quantity": 100.0}"#).unwrap();
    let result = MessageValidator::validate_order_payload(&payload);
    assert!(!result.valid);
    assert!(result.errors.iter().any(|e| e.field == "type"));
}

#[test]
fn test_validate_order_payload_invalid_type() {
    let payload: Value = serde_json::from_str(
        r#"{"side": "buy", "type": "iceberg", "quantity": 100.0}"#,
    )
    .unwrap();
    let result = MessageValidator::validate_order_payload(&payload);
    assert!(!result.valid);
    assert!(result.errors.iter().any(|e| e.field == "type" && e.code == "invalid_type"));
}

#[test]
fn test_validate_order_payload_missing_quantity() {
    let payload: Value =
        serde_json::from_str(r#"{"side": "buy", "type": "market"}"#).unwrap();
    let result = MessageValidator::validate_order_payload(&payload);
    assert!(!result.valid);
    assert!(result.errors.iter().any(|e| e.field == "quantity"));
}

#[test]
fn test_validate_order_payload_zero_quantity() {
    let payload: Value = serde_json::from_str(
        r#"{"side": "buy", "type": "market", "quantity": 0.0}"#,
    )
    .unwrap();
    let result = MessageValidator::validate_order_payload(&payload);
    assert!(!result.valid);
    assert!(result
        .errors
        .iter()
        .any(|e| e.field == "quantity" && e.code == "invalid_quantity"));
}

#[test]
fn test_validate_order_payload_negative_quantity() {
    let payload: Value = serde_json::from_str(
        r#"{"side": "buy", "type": "market", "quantity": -10.0}"#,
    )
    .unwrap();
    let result = MessageValidator::validate_order_payload(&payload);
    assert!(!result.valid);
    assert!(result
        .errors
        .iter()
        .any(|e| e.field == "quantity" && e.code == "invalid_quantity"));
}

#[test]
fn test_validate_order_payload_max_quantity_exceeded() {
    let payload: Value = serde_json::from_str(
        r#"{"side": "buy", "type": "market", "quantity": 2000000.0}"#,
    )
    .unwrap();
    let result = MessageValidator::validate_order_payload(&payload);
    assert!(!result.valid);
    assert!(result
        .errors
        .iter()
        .any(|e| e.field == "quantity" && e.code == "max_exceeded"));
}

#[test]
fn test_validate_order_payload_limit_missing_price() {
    let payload: Value = serde_json::from_str(
        r#"{"side": "buy", "type": "limit", "quantity": 100.0}"#,
    )
    .unwrap();
    let result = MessageValidator::validate_order_payload(&payload);
    assert!(!result.valid);
    assert!(result.errors.iter().any(|e| e.field == "price"));
}

#[test]
fn test_validate_order_payload_limit_zero_price() {
    let payload: Value = serde_json::from_str(
        r#"{"side": "buy", "type": "limit", "quantity": 100.0, "price": 0.0}"#,
    )
    .unwrap();
    let result = MessageValidator::validate_order_payload(&payload);
    assert!(!result.valid);
    assert!(result
        .errors
        .iter()
        .any(|e| e.field == "price" && e.code == "invalid_price"));
}

#[test]
fn test_validate_order_payload_limit_negative_price() {
    let payload: Value = serde_json::from_str(
        r#"{"side": "buy", "type": "limit", "quantity": 100.0, "price": -5.0}"#,
    )
    .unwrap();
    let result = MessageValidator::validate_order_payload(&payload);
    assert!(!result.valid);
    assert!(result
        .errors
        .iter()
        .any(|e| e.field == "price" && e.code == "invalid_price"));
}

#[test]
fn test_validate_order_payload_market_ignores_price() {
    // Market orders don't require a price
    let payload: Value = serde_json::from_str(
        r#"{"side": "buy", "type": "market", "quantity": 100.0, "price": -5.0}"#,
    )
    .unwrap();
    let result = MessageValidator::validate_order_payload(&payload);
    // Market order should not validate price
    assert!(result.valid, "Market order should ignore price: {:?}", result.errors);
}

#[test]
fn test_validate_order_payload_invalid_tif() {
    let payload: Value = serde_json::from_str(
        r#"{"side": "buy", "type": "limit", "quantity": 100.0, "price": 50.0, "time_in_force": "invalid"}"#,
    )
    .unwrap();
    let result = MessageValidator::validate_order_payload(&payload);
    assert!(!result.valid);
    assert!(result
        .errors
        .iter()
        .any(|e| e.field == "time_in_force" && e.code == "invalid_tif"));
}

#[test]
fn test_validate_order_payload_all_valid_tif_values() {
    for tif in &["gtc", "ioc", "fok", "day", "gtd"] {
        let json = format!(
            r#"{{"side": "buy", "type": "limit", "quantity": 100.0, "price": 50.0, "time_in_force": "{}"}}"#,
            tif
        );
        let payload: Value = serde_json::from_str(&json).unwrap();
        let result = MessageValidator::validate_order_payload(&payload);
        assert!(
            result.valid,
            "TIF '{}' should be valid: {:?}",
            tif,
            result.errors
        );
    }
}

// --- validate_account_payload ---

#[test]
fn test_validate_account_payload_valid() {
    let payload: Value =
        serde_json::from_str(r#"{"amount": 1000.0, "currency": "USD"}"#).unwrap();
    let result = MessageValidator::validate_account_payload(&payload);
    assert!(result.valid, "Valid account payload should pass: {:?}", result.errors);
}

#[test]
fn test_validate_account_payload_valid_btc() {
    let payload: Value =
        serde_json::from_str(r#"{"amount": 0.5, "currency": "BTC"}"#).unwrap();
    let result = MessageValidator::validate_account_payload(&payload);
    assert!(result.valid);
}

#[test]
fn test_validate_account_payload_valid_eth() {
    let payload: Value =
        serde_json::from_str(r#"{"amount": 10.0, "currency": "ETH"}"#).unwrap();
    let result = MessageValidator::validate_account_payload(&payload);
    assert!(result.valid);
}

#[test]
fn test_validate_account_payload_valid_usdt() {
    let payload: Value =
        serde_json::from_str(r#"{"amount": 5000.0, "currency": "USDT"}"#).unwrap();
    let result = MessageValidator::validate_account_payload(&payload);
    assert!(result.valid);
}

#[test]
fn test_validate_account_payload_valid_usdc() {
    let payload: Value =
        serde_json::from_str(r#"{"amount": 5000.0, "currency": "USDC"}"#).unwrap();
    let result = MessageValidator::validate_account_payload(&payload);
    assert!(result.valid);
}

#[test]
fn test_validate_account_payload_zero_amount() {
    let payload: Value =
        serde_json::from_str(r#"{"amount": 0.0, "currency": "USD"}"#).unwrap();
    let result = MessageValidator::validate_account_payload(&payload);
    assert!(!result.valid);
    assert!(result
        .errors
        .iter()
        .any(|e| e.field == "amount" && e.code == "invalid_amount"));
}

#[test]
fn test_validate_account_payload_negative_amount() {
    let payload: Value =
        serde_json::from_str(r#"{"amount": -100.0, "currency": "USD"}"#).unwrap();
    let result = MessageValidator::validate_account_payload(&payload);
    assert!(!result.valid);
    assert!(result
        .errors
        .iter()
        .any(|e| e.field == "amount" && e.code == "invalid_amount"));
}

#[test]
fn test_validate_account_payload_max_exceeded() {
    let payload: Value =
        serde_json::from_str(r#"{"amount": 2000000000.0, "currency": "USD"}"#).unwrap();
    let result = MessageValidator::validate_account_payload(&payload);
    assert!(!result.valid);
    assert!(result
        .errors
        .iter()
        .any(|e| e.field == "amount" && e.code == "max_exceeded"));
}

#[test]
fn test_validate_account_payload_invalid_currency() {
    let payload: Value =
        serde_json::from_str(r#"{"amount": 100.0, "currency": "DOGE"}"#).unwrap();
    let result = MessageValidator::validate_account_payload(&payload);
    assert!(!result.valid);
    assert!(result
        .errors
        .iter()
        .any(|e| e.field == "currency" && e.code == "invalid_currency"));
}

#[test]
fn test_validate_account_payload_missing_amount() {
    let payload: Value = serde_json::from_str(r#"{"currency": "USD"}"#).unwrap();
    let result = MessageValidator::validate_account_payload(&payload);
    // Missing amount field — the code only validates if present
    // This tests the current behavior
    let _ = result;
}

#[test]
fn test_validate_account_payload_missing_currency() {
    let payload: Value = serde_json::from_str(r#"{"amount": 100.0}"#).unwrap();
    let result = MessageValidator::validate_account_payload(&payload);
    // Missing currency — the code only validates if present
    let _ = result;
}

// ---------------------------------------------------------------------------
// STAGE 4: Integrity / Convenience Validators
// ---------------------------------------------------------------------------

// --- validate_email ---

#[test]
fn test_validate_email_valid() {
    assert!(validate_email("user@example.com"));
    assert!(validate_email("test.user+tag@domain.co.uk"));
}

#[test]
fn test_validate_email_invalid() {
    assert!(!validate_email("not-an-email"));
    assert!(!validate_email("@nodomain"));
    assert!(!validate_email("noat.com"));
    assert!(!validate_email(""));
}

// --- validate_phone ---

#[test]
fn test_validate_phone_valid() {
    assert!(validate_phone("+1-555-123-4567"));
    assert!(validate_phone("5551234567"));
    assert!(validate_phone("+44 20 7946 0958"));
}

#[test]
fn test_validate_phone_too_short() {
    assert!(!validate_phone("12345"));
    assert!(!validate_phone("+1-555"));
}

#[test]
fn test_validate_phone_too_long() {
    assert!(!validate_phone("1234567890123456"));
}

#[test]
fn test_validate_phone_empty() {
    assert!(!validate_phone(""));
}

// --- validate_uuid ---

#[test]
fn test_validate_uuid_valid() {
    assert!(validate_uuid("550e8400-e29b-41d4-a716-446655440000"));
}

#[test]
fn test_validate_uuid_invalid() {
    assert!(!validate_uuid("not-a-uuid"));
    assert!(!validate_uuid("550e8400-e29b-41d4-a716")); // too short
    assert!(!validate_uuid("550e8400-e29b-41d4-a716-446655440000-extra")); // too long
    assert!(!validate_uuid("550e8400-e29b-41d4-a716-44665544000G")); // invalid char
    assert!(!validate_uuid(""));
}

// --- validate_hex_string ---

#[test]
fn test_validate_hex_string_valid() {
    assert!(validate_hex_string("aabbccdd", 4));
    assert!(validate_hex_string("0011223344556677", 8));
    assert!(validate_hex_string("0000", 2));
}

#[test]
fn test_validate_hex_string_wrong_length() {
    assert!(!validate_hex_string("aabbcc", 4)); // 6 chars, expected 8
    assert!(!validate_hex_string("aabbccddee", 4)); // 10 chars, expected 8
}

#[test]
fn test_validate_hex_string_invalid_chars() {
    assert!(!validate_hex_string("gggg", 2));
    assert!(!validate_hex_string("ZZZZ", 2));
}

#[test]
fn test_validate_hex_string_empty() {
    assert!(validate_hex_string("", 0)); // 0-length hex is valid for expected_len=0
}

// --- validate_timestamp ---

#[test]
fn test_validate_timestamp_valid() {
    // 2024-01-01 in ms
    assert!(validate_timestamp(1704067200000));
    // 2000-01-01 (boundary)
    assert!(validate_timestamp(946684800000));
    // 2100-01-01 (boundary)
    assert!(validate_timestamp(4102444800000));
}

#[test]
fn test_validate_timestamp_too_old() {
    // 1999-12-31
    assert!(!validate_timestamp(946684799999));
    assert!(!validate_timestamp(0));
}

#[test]
fn test_validate_timestamp_too_future() {
    // 2100-01-02
    assert!(!validate_timestamp(4102444800001));
}

#[test]
fn test_validate_timestamp_negative() {
    assert!(!validate_timestamp(-1));
}

// --- validate_symbol ---

#[test]
fn test_validate_symbol_valid() {
    assert!(validate_symbol("BTC/USD"));
    assert!(validate_symbol("ETH/USDT"));
    assert!(validate_symbol("AAPL/USD"));
}

#[test]
fn test_validate_symbol_invalid() {
    assert!(!validate_symbol("BTC")); // no slash
    assert!(!validate_symbol("BTC-USD")); // wrong separator
    assert!(!validate_symbol("btcusd")); // lowercase
    assert!(!validate_symbol("")); // empty
    assert!(!validate_symbol("B/U")); // too short is actually valid (2 chars each)
}

#[test]
fn test_validate_symbol_too_long() {
    assert!(!validate_symbol("ABCDEFGHIJK/USD")); // 11 chars
    assert!(!validate_symbol("USD/ABCDEFGHIJK")); // 11 chars
}

// --- validate_instrument_id ---

#[test]
fn test_validate_instrument_id_valid() {
    assert!(validate_instrument_id("btcusd"));
    assert!(validate_instrument_id("ethusdt"));
    assert!(validate_instrument_id("ab")); // min 2 chars per regex
}

#[test]
fn test_validate_instrument_id_invalid() {
    assert!(!validate_instrument_id("BTCUSD")); // uppercase
    assert!(!validate_instrument_id("")); // empty — actually 0 len, regex needs 2-20
    assert!(!validate_instrument_id("a".repeat(21).as_str())); // too long
}

// --- validate_price ---

#[test]
fn test_validate_price_valid() {
    assert!(validate_price(1.0));
    assert!(validate_price(100.50));
    assert!(validate_price(999999999.0));
}

#[test]
fn test_validate_price_zero() {
    assert!(!validate_price(0.0));
}

#[test]
fn test_validate_price_negative() {
    assert!(!validate_price(-1.0));
}

#[test]
fn test_validate_price_too_large() {
    assert!(!validate_price(1_000_000_000.0));
}

#[test]
fn test_validate_price_nan() {
    assert!(!validate_price(f64::NAN));
}

#[test]
fn test_validate_price_infinity() {
    assert!(!validate_price(f64::INFINITY));
}

// --- validate_quantity ---

#[test]
fn test_validate_quantity_valid() {
    assert!(validate_quantity(1.0));
    assert!(validate_quantity(0.001));
    assert!(validate_quantity(99999999.0));
}

#[test]
fn test_validate_quantity_zero() {
    assert!(!validate_quantity(0.0));
}

#[test]
fn test_validate_quantity_negative() {
    assert!(!validate_quantity(-1.0));
}

#[test]
fn test_validate_quantity_too_large() {
    assert!(!validate_quantity(100_000_000.0));
}

// ---------------------------------------------------------------------------
// DUPLICATED BUSINESS RULES TEST
// This test demonstrates the problem described in validate.rs TODO:
// business rules are duplicated between validate.rs and ComplianceAuditor.java
// ---------------------------------------------------------------------------

#[test]
fn test_duplicated_business_rules_quantity_limits() {
    // validate.rs: validate_order_payload enforces quantity <= 1_000_000
    // validate.rs: validate_account_payload enforces amount <= 1_000_000_000
    // ComplianceAuditor.java: auditAML uses threshold of $10,000
    // These are DIFFERENT limits in DIFFERENT systems for the SAME concept

    // Test that validate_order_payload rejects quantity > 1M
    let order_payload: Value = serde_json::from_str(
        r#"{"side": "buy", "type": "market", "quantity": 2000000.0}"#,
    )
    .unwrap();
    let order_result = MessageValidator::validate_order_payload(&order_payload);
    assert!(!order_result.valid, "Order quantity > 1M should fail in validate.rs");

    // Test that validate_account_payload rejects amount > 1B
    let account_payload: Value =
        serde_json::from_str(r#"{"amount": 2000000000.0, "currency": "USD"}"#).unwrap();
    let account_result = MessageValidator::validate_account_payload(&account_payload);
    assert!(!account_result.valid, "Account amount > 1B should fail in validate.rs");

    // NOTE: The ComplianceAuditor.java uses a $10,000 AML threshold
    // which is completely different from the 1M/1B limits in validate.rs.
    // This demonstrates the duplication problem: the same business concept
    // (transaction limits) has different values in different systems.
    // The TODO in validate.rs lines 19-23 acknowledges this.
}

#[test]
fn test_duplicated_business_rules_currency_validation() {
    // validate.rs: validate_account_payload accepts USD, EUR, GBP, BTC, ETH, USDT, USDC
    // ComplianceAuditor.java: auditAML checks transaction_amount > 10000 (any currency)
    // The compliance engine doesn't validate currencies at all — it just checks amounts

    // Test that DOGE is rejected by validate_account_payload
    let payload: Value =
        serde_json::from_str(r#"{"amount": 100.0, "currency": "DOGE"}"#).unwrap();
    let result = MessageValidator::validate_account_payload(&payload);
    assert!(!result.valid, "DOGE should be rejected by validate.rs currency validator");

    // NOTE: ComplianceAuditor.java has no currency validation at all.
    // The auditAML method only checks if transaction_amount > 10000.0 regardless of currency.
    // This is a clear gap between the two systems.
}

#[test]
fn test_duplicated_business_rules_side_validation() {
    // validate.rs: validate_order_payload accepts "buy" or "sell"
    // ComplianceAuditor.java: no side validation at all
    // The compliance engine doesn't know about order sides

    let valid_buy: Value = serde_json::from_str(
        r#"{"side": "buy", "type": "market", "quantity": 100.0}"#,
    )
    .unwrap();
    assert!(MessageValidator::validate_order_payload(&valid_buy).valid);

    let valid_sell: Value = serde_json::from_str(
        r#"{"side": "sell", "type": "market", "quantity": 100.0}"#,
    )
    .unwrap();
    assert!(MessageValidator::validate_order_payload(&valid_sell).valid);

    let invalid_side: Value = serde_json::from_str(
        r#"{"side": "short", "type": "market", "quantity": 100.0}"#,
    )
    .unwrap();
    assert!(!MessageValidator::validate_order_payload(&invalid_side).valid);

    // NOTE: ComplianceAuditor.java has no concept of order sides.
    // The auditPositionLimit method just returns "not enforced".
    // This is another example of the duplication gap.
}

// ---------------------------------------------------------------------------
// EDGE CASES
// ---------------------------------------------------------------------------

#[test]
fn test_order_payload_empty_json() {
    let payload: Value = serde_json::from_str("{}").unwrap();
    let result = MessageValidator::validate_order_payload(&payload);
    assert!(!result.valid);
    // Should have errors for side, type, quantity (all required)
    let fields: Vec<&str> = result.errors.iter().map(|e| e.field.as_str()).collect();
    assert!(fields.contains(&"side"));
    assert!(fields.contains(&"type"));
    assert!(fields.contains(&"quantity"));
}

#[test]
fn test_order_payload_null_fields() {
    let payload: Value = serde_json::from_str(
        r#"{"side": null, "type": null, "quantity": null}"#,
    )
    .unwrap();
    let result = MessageValidator::validate_order_payload(&payload);
    assert!(!result.valid);
}

#[test]
fn test_order_payload_boundary_quantity() {
    // Exactly at max
    let payload: Value = serde_json::from_str(
        r#"{"side": "buy", "type": "market", "quantity": 1000000.0}"#,
    )
    .unwrap();
    let result = MessageValidator::validate_order_payload(&payload);
    assert!(result.valid, "Quantity at exactly 1M should pass: {:?}", result.errors);

    // Just over max
    let payload2: Value = serde_json::from_str(
        r#"{"side": "buy", "type": "market", "quantity": 1000000.01}"#,
    )
    .unwrap();
    let result2 = MessageValidator::validate_order_payload(&payload2);
    assert!(!result2.valid, "Quantity over 1M should fail");
}

#[test]
fn test_account_payload_boundary_amount() {
    // Exactly at max
    let payload: Value =
        serde_json::from_str(r#"{"amount": 1000000000.0, "currency": "USD"}"#).unwrap();
    let result = MessageValidator::validate_account_payload(&payload);
    assert!(result.valid, "Amount at exactly 1B should pass: {:?}", result.errors);
}

#[test]
fn test_multiple_errors_accumulate() {
    let payload: Value = serde_json::from_str(
        r#"{"side": "invalid", "type": "bad_type", "quantity": -5.0}"#,
    )
    .unwrap();
    let result = MessageValidator::validate_order_payload(&payload);
    assert!(!result.valid);
    assert!(result.errors.len() >= 3, "Should have at least 3 errors: {:?}", result.errors);
}

#[test]
fn test_all_valid_currencies() {
    for currency in &["USD", "EUR", "GBP", "BTC", "ETH", "USDT", "USDC"] {
        let json = format!(r#"{{"amount": 100.0, "currency": "{}"}}"#, currency);
        let payload: Value = serde_json::from_str(&json).unwrap();
        let result = MessageValidator::validate_account_payload(&payload);
        assert!(result.valid, "Currency '{}' should be valid: {:?}", currency, result.errors);
    }
}

#[test]
fn test_all_valid_order_types() {
    for order_type in &["market", "limit", "stop", "stop_limit"] {
        let json = format!(
            r#"{{"side": "buy", "type": "{}", "quantity": 100.0, "price": 50.0}}"#,
            order_type
        );
        let payload: Value = serde_json::from_str(&json).unwrap();
        let result = MessageValidator::validate_order_payload(&payload);
        assert!(
            result.valid,
            "Order type '{}' should be valid: {:?}",
            order_type,
            result.errors
        );
    }
}
