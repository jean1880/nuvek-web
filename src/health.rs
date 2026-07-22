//! A minimal health/readiness route.

use axum::{routing::get, Json, Router};
use serde_json::{json, Value};

/// A `Router` exposing `GET /healthz` → `{"status":"ok"}`. Merge it into the app router:
///
/// ```no_run
/// use axum::Router;
/// let app: Router = Router::new().merge(nuvek_web::health::routes());
/// ```
pub fn routes() -> Router {
    Router::new().route("/healthz", get(healthz))
}

async fn healthz() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}
