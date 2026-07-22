//! Tracing initialization, consistent across nuvek services.

use tracing_subscriber::{fmt, prelude::*, EnvFilter};

/// Initialize the global tracing subscriber with an `RUST_LOG` env-filter,
/// defaulting to `info` when unset.
///
/// Safe to call once at startup. Uses `try_init` internally, so a second call (e.g. in
/// a test harness) is a no-op rather than a panic.
pub fn init() {
    init_with_default("info");
}

/// Like [`init`] but with a caller-supplied default filter directive
/// (e.g. `"info,my_crate=debug"`) used when `RUST_LOG` is unset.
pub fn init_with_default(default_directive: &str) {
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default_directive));
    let _ = tracing_subscriber::registry()
        .with(fmt::layer())
        .with(filter)
        .try_init();
}
