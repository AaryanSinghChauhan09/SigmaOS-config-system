use crate::error::ConfigError;
use crate::schema::Config;

/// Serialise `config` to a pretty-printed JSON string terminated with `\n`.
pub fn config_to_json(config: &Config) -> Result<String, serde_json::Error> {
    let mut s = serde_json::to_string_pretty(config)?;
    s.push('\n');
    Ok(s)
}

/// Serialise a validation result to a JSON string terminated with `\n`.
///
/// - `Ok(())` → `{"valid":true}\n`
/// - `Err(e)`  → `{"valid":false,"error":"<message>"}\n`
pub fn validate_result_to_json(result: Result<(), &ConfigError>) -> String {
    let mut s = match result {
        Ok(()) => r#"{"valid":true}"#.to_string(),
        Err(e) => {
            let msg = e.to_string();
            // Escape the message as a JSON string value.
            let escaped = serde_json::Value::String(msg).to_string();
            format!(r#"{{"valid":false,"error":{escaped}}}"#)
        }
    };
    s.push('\n');
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::Config;

    #[test]
    fn config_to_json_contains_desktop_key() {
        // Arrange
        let cfg = Config::default();
        // Act
        let json_str = config_to_json(&cfg).unwrap();
        // Assert
        let v: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        assert!(v.get("desktop").is_some(), "desktop key must be present");
    }

    #[test]
    fn validate_result_ok_produces_valid_true() {
        // Arrange / Act
        let s = validate_result_to_json(Ok(()));
        // Assert
        assert_eq!(s.trim(), r#"{"valid":true}"#);
        let v: serde_json::Value = serde_json::from_str(s.trim()).unwrap();
        assert_eq!(v["valid"], true);
    }

    #[test]
    fn validate_result_err_produces_valid_false_with_error() {
        // Arrange
        let err = ConfigError::Validation("Font size must be between 6 and 72".to_string());
        // Act
        let s = validate_result_to_json(Err(&err));
        // Assert
        let v: serde_json::Value = serde_json::from_str(s.trim()).unwrap();
        assert_eq!(v["valid"], false);
        let error_field = v["error"].as_str().expect("error field must be a string");
        assert!(!error_field.is_empty(), "error field must be non-empty");
        assert!(error_field.contains("Font size"));
    }

    #[test]
    fn json_output_is_valid_utf8_and_newline_terminated() {
        let cfg = Config::default();
        let s = config_to_json(&cfg).unwrap();
        assert!(s.ends_with('\n'));
        // Every byte is valid UTF-8 (guaranteed by String, but let's be explicit)
        assert!(std::str::from_utf8(s.as_bytes()).is_ok());
    }
}
