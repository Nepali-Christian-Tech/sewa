//! The web server (release 1b onward): the API and the built app.
//!
//! Split into a library and a small `main.rs` so the tests can build the
//! router and call it directly, without opening a network port.

pub mod api;
pub mod api_songs;
pub mod app;
pub mod auth;
pub mod backup;
pub mod config;
pub mod db;
pub mod editors;
pub mod error;
pub mod library;
pub mod limit;
pub mod lists;
pub mod relay;
pub mod reports;
pub mod review;
pub mod songstore;
