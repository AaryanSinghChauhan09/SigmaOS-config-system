//! JSON output helpers for the `show` and `validate` subcommands.

use crate::error::ConfigError;
use crate::schema::Config;

/// Serialize a [`Config`] to a JSON string with a trailing newline.
pub fn config_to_json(config: &Config) -> Result<String, ConfigError> {
    let mut s = serde_json::to_string_pretty(config)?;
    s.push('\n');
    Ok(s)
}

/// Serialize a validation result to a JSON string with a trailing newline.
///
/// `{"valid":true}` on success; `{"valid":false,"error":"<message>"}` on failure.
pub fn validate_result_to_json(result: Result<(), &ConfigError>) -> String {
    let s = match result {
        Ok(()) => r#"{"valid":true}"#.to_string(),
        Err(e) => format!(
            r#"{{"valid":false,"error":{}}}"#,
            json_string(&e.to_string())
        ),
    };
    format!("{s}\n")
}

/// Escape a string as a JSON string literal (including surrounding quotes).
fn json_string(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema::Config;

    #[test]
    fn config_to_json_has_desktop_key() {
        let cfg = Config::default();
        let out = config_to_json(&cfg).unwrap();
        assert!(out.ends_with('\n'));
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert!(v.get("desktop").is_some(), "expected 'desktop' key in JSON");
    }

    #[test]
    fn validate_result_to_json_ok() {
        let out = validate_result_to_json(Ok(()));
        assert_eq!(out, "{\"valid\":true}\n");
    }

    #[test]
    fn validate_result_to_json_err_contains_valid_false_and_error() {
        let err = ConfigError::Validation("bad value".to_string());
        let out = validate_result_to_json(Err(&err));
        assert!(out.ends_with('\n'));
        let v: serde_json::Value = serde_json::from_str(out.trim()).unwrap();
        assert_eq!(v["valid"], false);
        let error_field = v["error"].as_str().unwrap_or("");
        assert!(!error_field.is_empty(), "expected non-empty error field");
    }
}
