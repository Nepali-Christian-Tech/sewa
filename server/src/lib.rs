//! The web server (release 1b onward): the API and the built app.
//!
//! Split into a library and a small `main.rs` so the tests can build the
//! router and call it directly, without opening a network port.

pub mod app;
pub mod config;
pub mod db;
