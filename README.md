# nuvek-web

[![CI](https://github.com/jean1880/nuvek-web/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/jean1880/nuvek-web/actions/workflows/ci.yml)

Shared backend capabilities for nuvek homelab Rust services — the common scaffold behind
`debian-maintainer`, `neo4j-graph-viz`, and future tools. The servers stay **completely
separate binaries**; they import only the boilerplate that makes sense from here.

Homelab-internal, consumed as a **git dependency** pinned to a tag (no crates.io by default).

## Secret invariant (hard guarantee)

This crate is **secret-free by construction.** It ships env-var *readers* — never values —
holds no credentials, no `.env`, no config literals, and never logs a config value.
gitleaks-gated on every commit. It is safe to make public unchanged.

## Features

| Feature | Provides | Deps pulled |
|---------|----------|-------------|
| `config` (default) | `required_env` / `env_or` / `optional_env` / `env_flag` | std only |
| `telemetry` (default) | `telemetry::init()` — tracing subscriber w/ `RUST_LOG` filter | tracing-subscriber |
| `web` (default) | `serve` (SPA static + `index.html` fallback), `error::AppError`, `health::routes()` | axum, tower-http, tokio, serde_json |

Trim what you don't need:

```toml
# just env readers + tracing, no axum:
nuvek-web = { git = "https://github.com/jean1880/nuvek-web", tag = "v0.1.1", default-features = false, features = ["config", "telemetry"] }
```

## Usage

```rust
use axum::Router;
use nuvek_web::{serve, health, telemetry, config};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    telemetry::init();
    let port = config::env_or("PORT", "8080");

    let app = Router::new()
        .merge(health::routes())          // GET /healthz
        // ... your API routes ...
        ;
    // Serve the built Vite SPA (container path or local fallback):
    let app = serve::attach_spa(app, serve::SpaAssets::detect(&["/app/dist", "frontend/dist"]));

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
```

## Develop

```bash
cargo fmt --check
cargo clippy --all-features -- -D warnings
cargo test --all-features
```

## Provenance

The SPA-serving, tracing, error, and health patterns were lifted and generalized from
`debian-maintainer`'s `src/web.rs` / `main.rs` (the reference implementation). See
`~/scripts/plans/ACTIVE_2026-07-16_shared-ui-rust-standardization.md`.
