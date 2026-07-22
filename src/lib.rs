//! # nuvek-web
//!
//! Shared backend capabilities for nuvek Rust services (`debian-maintainer`,
//! `neo4j-graph-viz`, and future tools). Import à la carte via features — the servers
//! stay completely separate binaries that share only this common scaffold.
//!
//! ## Secret invariant
//!
//! This crate is **secret-free by construction**. It ships env-var *readers*
//! ([`config`]), never values; it holds no credentials, no `.env`, no config literals.
//! It never logs a config value. This is a hard guarantee — the crate is safe to make
//! public unchanged.
//!
//! ## Features
//!
//! - `config` — env-var readers ([`config::required_env`], [`config::env_or`]).
//! - `telemetry` — tracing subscriber init ([`telemetry::init`]).
//! - `web` — axum SPA serving ([`serve`]), error responses ([`error`]), health ([`health`]).

#![warn(missing_docs)]

#[cfg(feature = "config")]
pub mod config;

#[cfg(feature = "telemetry")]
pub mod telemetry;

#[cfg(feature = "web")]
pub mod error;

#[cfg(feature = "web")]
pub mod health;

#[cfg(feature = "web")]
pub mod serve;
