//! Single-page-app serving: static assets + `index.html` fallback.
//!
//! Mirrors the pattern used across nuvek services — serve a Vite `dist/` build:
//! `/assets/*` from `dist/assets`, `/vite.svg` if present, and every unmatched route
//! falls back to `index.html` so client-side routing works.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::{
    extract::Extension,
    http::{header, StatusCode},
    response::IntoResponse,
    routing::get,
    Router,
};
use tower_http::services::ServeDir;

/// Resolved paths to a built SPA's `dist/` directory and its key files.
#[derive(Clone, Debug)]
pub struct SpaAssets {
    /// The `dist/` directory (contains `index.html`, `assets/`, optionally `vite.svg`).
    pub dist_dir: PathBuf,
    /// `dist/index.html`.
    pub index_path: PathBuf,
    /// `dist/vite.svg`.
    pub vite_svg_path: PathBuf,
}

impl SpaAssets {
    /// Build from an explicit `dist/` directory.
    pub fn new(dist_dir: impl Into<PathBuf>) -> Self {
        let dist_dir = dist_dir.into();
        let index_path = dist_dir.join("index.html");
        let vite_svg_path = dist_dir.join("vite.svg");
        Self {
            dist_dir,
            index_path,
            vite_svg_path,
        }
    }

    /// Auto-detect the `dist/` directory from an ordered list of candidate paths,
    /// choosing the first that exists (e.g. `["/app/dist", "frontend/dist"]` covers the
    /// container and local-dev layouts). Falls back to the **last** candidate when none
    /// exist yet, so startup ordering (build-then-serve) still works.
    pub fn detect(candidates: &[&str]) -> Self {
        let chosen = candidates
            .iter()
            .find(|c| Path::new(c).is_dir())
            .or_else(|| candidates.last())
            .copied()
            .unwrap_or("dist");
        Self::new(chosen)
    }
}

/// Attach SPA serving to `router`: `/assets` (static), `/vite.svg`, and an `index.html`
/// fallback for all unmatched routes. Register app/API routes **before** calling this so
/// they take precedence over the catch-all fallback.
///
/// `router` must be a `Router<()>` — i.e. any host-specific state must already be applied
/// with `.with_state(...)` before merging your API routes in and calling this. The asset
/// paths are injected as an [`Extension`] (rather than typed `State`) precisely so this
/// helper stays state-agnostic and composes with any host router without a generic parameter.
pub fn attach_spa(router: Router, assets: SpaAssets) -> Router {
    let assets_dir = assets.dist_dir.join("assets");
    router
        .nest_service("/assets", ServeDir::new(assets_dir))
        .route("/vite.svg", get(handler_vite_svg))
        .fallback(handler_spa)
        .layer(Extension(Arc::new(assets)))
}

/// Serve `index.html` with no-store cache headers (so a redeploy is picked up immediately).
async fn handler_spa(Extension(assets): Extension<Arc<SpaAssets>>) -> impl IntoResponse {
    match tokio::fs::read_to_string(&assets.index_path).await {
        Ok(html) => (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, "text/html"),
                (header::CACHE_CONTROL, "no-cache, no-store, must-revalidate"),
            ],
            html,
        )
            .into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn handler_vite_svg(Extension(assets): Extension<Arc<SpaAssets>>) -> impl IntoResponse {
    match tokio::fs::read(&assets.vite_svg_path).await {
        Ok(bytes) => (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "image/svg+xml")],
            bytes,
        )
            .into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_falls_back_to_last_when_none_exist() {
        let a = SpaAssets::detect(&["/no/such/dir/a", "/no/such/dir/b"]);
        assert_eq!(a.dist_dir, PathBuf::from("/no/such/dir/b"));
        assert_eq!(a.index_path, PathBuf::from("/no/such/dir/b/index.html"));
    }

    #[test]
    fn new_derives_child_paths() {
        let a = SpaAssets::new("/app/dist");
        assert_eq!(a.index_path, PathBuf::from("/app/dist/index.html"));
        assert_eq!(a.vite_svg_path, PathBuf::from("/app/dist/vite.svg"));
    }
}
