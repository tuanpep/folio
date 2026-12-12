//! Folio's API: posts, cover cards, social copy, and Facebook Page delivery.

#[cfg(test)]
mod api_tests;

pub mod clock;
pub mod config;
pub mod cover;
pub mod db;
pub mod enhance;
pub mod error;
pub mod llm;
pub mod media;
pub mod models;
pub mod publisher;
pub mod routes;
pub mod seed;
pub mod state;
pub mod textutil;
pub mod worker;
