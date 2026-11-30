//! Configuration from environment variables (CLAUDE.md hard rule 11: no
//! secrets or settings in the repository).
//!
//! | Variable | Default | Meaning |
//! |---|---|---|
//! | `WEBPRESENT_ADDR` | `127.0.0.1:8787` | Address to listen on. Caddy sits in front. |
//! | `WEBPRESENT_DB` | `webpresent.db` | Path of the SQLite file. |
//! | `WEBPRESENT_STATIC` | `app/dist` | The built app to serve. |
//! | `WEBPRESENT_LIBRARY` | `<static>/songs` | Where publishing writes the song library files. |
//! | `WEBPRESENT_SECURE_COOKIES` | `true` | `false` only for local testing over plain http on another machine. |
//! | `RUST_LOG` | `info` | Log detail (read by tracing-subscriber, not here). |

use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub addr: SocketAddr,
    pub db_path: PathBuf,
    pub static_dir: PathBuf,
    /// Where publishing writes `index.json`, `all.json`, `manifest.json`.
    pub library_dir: PathBuf,
    /// Mark the session cookie `Secure` (sent over HTTPS only). Browsers
    /// also accept it on http://localhost, so this stays on except for
    /// testing over plain http from another device.
    pub secure_cookies: bool,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ConfigError {
    #[error("WEBPRESENT_ADDR {0:?} is not an address like 127.0.0.1:8787")]
    BadAddr(String),
    #[error("{0} is set but empty")]
    Empty(&'static str),
    #[error("WEBPRESENT_SECURE_COOKIES must be true or false, found {0:?}")]
    BadBool(String),
}

impl Config {
    /// Reads the real environment.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_vars(&std::env::vars().collect())
    }

    /// Reads from a map, so tests do not have to change the process
    /// environment (which is shared by all tests running at once).
    pub fn from_vars(vars: &HashMap<String, String>) -> Result<Self, ConfigError> {
        // A closure that looks a name up and treats "set but blank" as an error.
        let get = |name: &'static str, default: &str| -> Result<String, ConfigError> {
            match vars.get(name) {
                Some(value) if value.trim().is_empty() => Err(ConfigError::Empty(name)),
                Some(value) => Ok(value.trim().to_string()),
                None => Ok(default.to_string()),
            }
        };
        let addr_text = get("WEBPRESENT_ADDR", "127.0.0.1:8787")?;
        let addr = addr_text
            .parse()
            .map_err(|_| ConfigError::BadAddr(addr_text.clone()))?;
        let static_dir = PathBuf::from(get("WEBPRESENT_STATIC", "app/dist")?);
        let library_dir = match vars.get("WEBPRESENT_LIBRARY") {
            Some(_) => PathBuf::from(get("WEBPRESENT_LIBRARY", "")?),
            None => static_dir.join("songs"),
        };
        Ok(Config {
            addr,
            db_path: PathBuf::from(get("WEBPRESENT_DB", "webpresent.db")?),
            static_dir,
            library_dir,
            secure_cookies: match get("WEBPRESENT_SECURE_COOKIES", "true")?
                .to_lowercase()
                .as_str()
            {
                "true" | "1" | "yes" => true,
                "false" | "0" | "no" => false,
                other => return Err(ConfigError::BadBool(other.to_string())),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn defaults() {
        let config = Config::from_vars(&vars(&[])).unwrap();
        assert_eq!(config.addr, "127.0.0.1:8787".parse().unwrap());
        assert_eq!(config.db_path, PathBuf::from("webpresent.db"));
        assert_eq!(config.static_dir, PathBuf::from("app/dist"));
        assert_eq!(config.library_dir, PathBuf::from("app/dist").join("songs"));
        assert!(config.secure_cookies);
    }

    #[test]
    fn reads_and_trims_values() {
        let config = Config::from_vars(&vars(&[
            ("WEBPRESENT_ADDR", " 0.0.0.0:9000 "),
            ("WEBPRESENT_DB", "/var/lib/webpresent/webpresent.db"),
            ("WEBPRESENT_STATIC", "/srv/webpresent"),
        ]))
        .unwrap();
        assert_eq!(config.addr, "0.0.0.0:9000".parse().unwrap());
        assert_eq!(
            config.db_path,
            PathBuf::from("/var/lib/webpresent/webpresent.db")
        );
    }

    #[test]
    fn errors_are_clear() {
        assert_eq!(
            Config::from_vars(&vars(&[("WEBPRESENT_ADDR", "localhost")])),
            Err(ConfigError::BadAddr("localhost".into()))
        );
        assert_eq!(
            Config::from_vars(&vars(&[("WEBPRESENT_DB", "  ")])),
            Err(ConfigError::Empty("WEBPRESENT_DB"))
        );
        assert_eq!(
            Config::from_vars(&vars(&[("WEBPRESENT_SECURE_COOKIES", "maybe")])),
            Err(ConfigError::BadBool("maybe".into()))
        );
        assert!(
            !Config::from_vars(&vars(&[("WEBPRESENT_SECURE_COOKIES", "false")]))
                .unwrap()
                .secure_cookies
        );
    }
}
