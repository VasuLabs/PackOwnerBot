use std::env;
use std::num::ParseIntError;
use std::path::PathBuf;

use thiserror::Error;

const DEFAULT_SESSION_PATH: &str = "packownerbot.session";

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ConfigError {
    #[error("environment variable {0} is not set")]
    Missing(&'static str),
    #[error("environment variable API_ID must be an integer")]
    InvalidApiId(#[source] ParseIntError),
}

pub struct Config {
    pub api_id: i32,
    pub api_hash: String,
    pub bot_token: String,
    pub session_path: PathBuf,
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|name| env::var(name).ok())
    }

    fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let optional = |name: &str| {
            lookup(name)
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty())
        };
        let required = |name: &'static str| optional(name).ok_or(ConfigError::Missing(name));

        Ok(Self {
            api_id: required("API_ID")?
                .parse()
                .map_err(ConfigError::InvalidApiId)?,
            api_hash: required("API_HASH")?,
            bot_token: required("BOT_TOKEN")?,
            session_path: optional("SESSION_PATH")
                .unwrap_or_else(|| DEFAULT_SESSION_PATH.to_owned())
                .into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn load(pairs: &[(&str, &str)]) -> Result<Config, ConfigError> {
        let map: HashMap<&str, &str> = pairs.iter().copied().collect();
        Config::from_lookup(|name| map.get(name).map(|value| (*value).to_owned()))
    }

    #[test]
    fn reads_and_trims_values() {
        let config = load(&[
            ("API_ID", " 12345 "),
            ("API_HASH", "abcdef\n"),
            ("BOT_TOKEN", "1:token"),
            ("SESSION_PATH", "/tmp/bot.session"),
        ])
        .unwrap();

        assert_eq!(config.api_id, 12345);
        assert_eq!(config.api_hash, "abcdef");
        assert_eq!(config.bot_token, "1:token");
        assert_eq!(config.session_path, PathBuf::from("/tmp/bot.session"));
    }

    #[test]
    fn session_path_has_a_default() {
        let config = load(&[("API_ID", "1"), ("API_HASH", "h"), ("BOT_TOKEN", "t")]).unwrap();

        assert_eq!(config.session_path, PathBuf::from(DEFAULT_SESSION_PATH));
    }

    #[test]
    fn blank_values_count_as_missing() {
        let error = load(&[("API_ID", "1"), ("API_HASH", "  "), ("BOT_TOKEN", "t")]).err();

        assert_eq!(error, Some(ConfigError::Missing("API_HASH")));
    }

    #[test]
    fn rejects_a_non_numeric_api_id() {
        let result = load(&[("API_ID", "abc"), ("API_HASH", "h"), ("BOT_TOKEN", "t")]);

        assert!(matches!(result, Err(ConfigError::InvalidApiId(_))));
    }
}
