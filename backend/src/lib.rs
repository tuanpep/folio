//! Folio's API: public posts, an admin desk, and a bearer-token bot API.

#[cfg(test)]
mod api_tests;

pub mod auth;
pub mod clock;
pub mod config;
pub mod cover;
pub mod db;
pub mod error;
pub mod media;
pub mod models;
pub mod routes;
pub mod seed;
pub mod state;
pub mod textutil;
