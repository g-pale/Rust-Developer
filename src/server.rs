use axum::{
    routing::{get, post},
    Router,
};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::TcpListener;

use crate::api::handlers::*;
use crate::domain::engine::AppState;

// @req FR-API-001
// @req FR-API-002
// @req FR-API-003
// @req FR-API-004
// @req FR-API-005
pub fn app(app_state: Arc<AppState>) -> Router {
    Router::new()
        .route("/healthcheck", get(healthcheck))
        .route("/stats", get(get_stats))
        .route("/requirements", get(get_requirements))
        .route("/requirements/:requirementId", get(get_requirement_detail))
        .route("/annotations", get(get_annotations))
        .route("/tasks", get(get_tasks))
        .route("/scan", get(get_scan_state))
        .route("/scan", post(trigger_scan))
        .with_state(app_state)
}

// @req FR-API-005
pub async fn start_server(
    port: u16,
    requirements: PathBuf,
    tasks: PathBuf,
    source_roots: Vec<PathBuf>,
) -> Result<(), std::io::Error> {
    let app_state = Arc::new(AppState::new(requirements, tasks, source_roots));
    let a = app(app_state);

    let addr = format!("0.0.0.0:{}", port);
    let listener = TcpListener::bind(&addr).await?;
    println!("Server running at http://{}", addr);

    axum::serve(listener, a).await?;
    Ok(())
}
