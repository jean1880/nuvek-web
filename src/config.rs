//! Env-first configuration readers.
//!
//! **Secret-safe:** errors and logs carry the variable *name* only — never its value.
//! Consumers own their fallbacks (e.g. a NAS-IP default) and their typed config structs;
//! this module just reads the environment.

/// Error reading a required environment variable. Carries the key name only.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ConfigError {
    /// A required variable was unset or not valid Unicode. Holds the KEY name, not a value.
    #[error("required environment variable `{0}` is not set")]
    Missing(String),
}

/// Read a required environment variable.
///
/// On absence returns [`ConfigError::Missing`] containing the **key name only** — the
/// value is never captured, so it cannot leak into an error message or log line.
pub fn required_env(key: &str) -> Result<String, ConfigError> {
    std::env::var(key).map_err(|_| ConfigError::Missing(key.to_string()))
}

/// Read an environment variable, falling back to `default` when unset/invalid.
#[must_use]
pub fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

/// Read an optional environment variable (`None` when unset/invalid).
#[must_use]
pub fn optional_env(key: &str) -> Option<String> {
    std::env::var(key).ok()
}

/// Read a boolean-ish env var: `1`/`true`/`yes`/`on` (case-insensitive) are true.
#[must_use]
pub fn env_flag(key: &str, default: bool) -> bool {
    match std::env::var(key) {
        Ok(v) => matches!(
            v.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes" | "on"
        ),
        Err(_) => default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_or_uses_default_when_unset() {
        // A key that is overwhelmingly unlikely to exist.
        assert_eq!(env_or("NUVEK_WEB_TEST_UNSET_XYZ", "fallback"), "fallback");
    }

    #[test]
    fn required_env_missing_reports_key_not_value() {
        let err = required_env("NUVEK_WEB_TEST_UNSET_XYZ").unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("NUVEK_WEB_TEST_UNSET_XYZ"));
    }

    #[test]
    fn env_flag_parses_truthy() {
        std::env::set_var("NUVEK_WEB_TEST_FLAG", "TRUE");
        assert!(env_flag("NUVEK_WEB_TEST_FLAG", false));
        std::env::set_var("NUVEK_WEB_TEST_FLAG", "0");
        assert!(!env_flag("NUVEK_WEB_TEST_FLAG", true));
        std::env::remove_var("NUVEK_WEB_TEST_FLAG");
    }
}
