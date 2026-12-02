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
//! | `WEBPRESENT_BACKUP_DIR` | `backups` next to the database | Where the daily database backups go; `off` for none. |
//! | `WEBPRESENT_BACKUP_KEEP` | `14` | How many backups to keep. |
//! | `WEBPRESENT_LIST_EXPIRY_DAYS` | `90` | Shared lists nobody opens for this many days are deleted. |
//! | `WEBPRESENT_MAX_ROOMS` | `300` | Live relay rooms open at once on the whole server (set from the 1c-06 load check). |
//! | `WEBPRESENT_ROOMS_PER_ADDRESS` | `5` | Live rooms one address may have open (raise only for a load test). |
//! | `WEBPRESENT_MAX_FOLLOWERS` | `5000` | Phones following along on the whole server (task 2d-03; 250 per room at most; about 12 KB each, from the load check). |
//! | `WEBPRESENT_TRUST_PRIVATE_PROXY` | `false` | `true` when the reverse proxy reaches the server from a private network (Docker): its `X-Forwarded-For` is then believed, so rate limits see each visitor's own address. |
//! | `RUST_LOG` | `info` | Log detail (read by tracing-subscriber, not here). |

use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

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
    /// Daily backups go here; None when turned off.
    pub backup_dir: Option<PathBuf>,
    pub backup_keep: usize,
    pub list_expiry_days: u32,
    pub max_rooms: usize,
    pub rooms_per_address: usize,
    pub max_followers: usize,
    /// Believe `X-Forwarded-For` from private network peers too (see auth::client_ip).
    pub trust_private_proxy: bool,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ConfigError {
    #[error("WEBPRESENT_ADDR {0:?} is not an address like 127.0.0.1:8787")]
    BadAddr(String),
    #[error("{0} is set but empty")]
    Empty(&'static str),
    #[error(
        "WEBPRESENT_SECURE_COOKIES and WEBPRESENT_TRUST_PRIVATE_PROXY must be true or false, found {0:?}"
    )]
    BadBool(String),
    #[error("WEBPRESENT_BACKUP_KEEP must be a number from 1 to 1000, found {0:?}")]
    BadKeep(String),
    #[error("WEBPRESENT_LIST_EXPIRY_DAYS must be a number from 1 to 3650, found {0:?}")]
    BadExpiry(String),
    #[error("WEBPRESENT_MAX_ROOMS must be a number from 1 to 100000, found {0:?}")]
    BadMaxRooms(String),
    #[error("WEBPRESENT_ROOMS_PER_ADDRESS must be a number from 1 to 100000, found {0:?}")]
    BadPerAddress(String),
    #[error("WEBPRESENT_MAX_FOLLOWERS must be a number from 0 to 1000000, found {0:?}")]
    BadMaxFollowers(String),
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
        let db_path = PathBuf::from(get("WEBPRESENT_DB", "webpresent.db")?);
        let backup_dir = match vars.get("WEBPRESENT_BACKUP_DIR") {
            Some(_) if get("WEBPRESENT_BACKUP_DIR", "")?.eq_ignore_ascii_case("off") => None,
            Some(_) => Some(PathBuf::from(get("WEBPRESENT_BACKUP_DIR", "")?)),
            // `parent()` of a bare file name is "", which means the current folder.
            None => Some(db_path.parent().unwrap_or(Path::new("")).join("backups")),
        };
        let keep_text = get("WEBPRESENT_BACKUP_KEEP", "14")?;
        let backup_keep = keep_text
            .parse::<usize>()
            .ok()
            .filter(|n| (1..=1000).contains(n))
            .ok_or_else(|| ConfigError::BadKeep(keep_text.clone()))?;
        let expiry_text = get("WEBPRESENT_LIST_EXPIRY_DAYS", "90")?;
        let list_expiry_days = expiry_text
            .parse::<u32>()
            .ok()
            .filter(|n| (1..=3650).contains(n))
            .ok_or_else(|| ConfigError::BadExpiry(expiry_text.clone()))?;
        let rooms_text = get("WEBPRESENT_MAX_ROOMS", "300")?;
        let max_rooms = rooms_text
            .parse::<usize>()
            .ok()
            .filter(|n| (1..=100_000).contains(n))
            .ok_or_else(|| ConfigError::BadMaxRooms(rooms_text.clone()))?;
        let per_text = get("WEBPRESENT_ROOMS_PER_ADDRESS", "5")?;
        let rooms_per_address = per_text
            .parse::<usize>()
            .ok()
            .filter(|n| (1..=100_000).contains(n))
            .ok_or_else(|| ConfigError::BadPerAddress(per_text.clone()))?;
        let followers_text = get("WEBPRESENT_MAX_FOLLOWERS", "5000")?;
        let max_followers = followers_text
            .parse::<usize>()
            .ok()
            .filter(|n| *n <= 1_000_000)
            .ok_or_else(|| ConfigError::BadMaxFollowers(followers_text.clone()))?;
        Ok(Config {
            max_followers,
            addr,
            db_path,
            rooms_per_address,
            backup_dir,
            backup_keep,
            list_expiry_days,
            max_rooms,
            static_dir,
            library_dir,
            secure_cookies: parse_bool(&get("WEBPRESENT_SECURE_COOKIES", "true")?)?,
            trust_private_proxy: parse_bool(&get("WEBPRESENT_TRUST_PRIVATE_PROXY", "false")?)?,
        })
    }
}

fn parse_bool(text: &str) -> Result<bool, ConfigError> {
    match text.to_lowercase().as_str() {
        "true" | "1" | "yes" => Ok(true),
        "false" | "0" | "no" => Ok(false),
        other => Err(ConfigError::BadBool(other.to_string())),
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
        assert!(!config.trust_private_proxy);
        assert_eq!(config.backup_dir, Some(PathBuf::from("backups")));
        assert_eq!(config.backup_keep, 14);
        assert_eq!(config.list_expiry_days, 90);
    }

    #[test]
    fn backup_settings() {
        let config =
            Config::from_vars(&vars(&[("WEBPRESENT_DB", "/var/lib/w/webpresent.db")])).unwrap();
        assert_eq!(config.backup_dir, Some(PathBuf::from("/var/lib/w/backups")));
        let off = Config::from_vars(&vars(&[("WEBPRESENT_BACKUP_DIR", "OFF")])).unwrap();
        assert_eq!(off.backup_dir, None);
        let keep = Config::from_vars(&vars(&[("WEBPRESENT_BACKUP_KEEP", "30")])).unwrap();
        assert_eq!(keep.backup_keep, 30);
        assert_eq!(
            Config::from_vars(&vars(&[("WEBPRESENT_BACKUP_KEEP", "0")])),
            Err(ConfigError::BadKeep("0".into()))
        );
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
