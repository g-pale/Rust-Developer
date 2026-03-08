/// @req FR-API-001
/// @req FR-API-002
/// @req FR-API-003
/// @req FR-API-004
/// @req FR-API-005
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt; // for `collect`
use serde_json::Value;
use std::fs;
use std::sync::Arc;
use tempfile::TempDir;
use tower::ServiceExt; // for `oneshot`

use sdd_coverage::domain::engine::AppState;
use sdd_coverage::server::app;

fn setup_test_app() -> (axum::Router, TempDir) {
    let temp = TempDir::new().unwrap();

    let reqs_path = temp.path().join("requirements.yaml");
    let reqs_yaml = r#"- id: FR-CORE-001
  type: FR
  title: 'Test 1'
  description: 'Desc'
  createdAt: 2026-03-08T10:00:00Z
  updatedAt: 2026-03-08T10:00:00Z
- id: AR-SAFE-001
  type: AR
  title: 'Test 2'
  description: 'Desc'
  createdAt: 2026-03-08T11:00:00Z
  updatedAt: 2026-03-08T11:00:00Z"#;
    fs::write(&reqs_path, reqs_yaml).unwrap();

    let tasks_path = temp.path().join("tasks.yaml");
    let tasks_yaml = r#"- id: TASK-CORE-001
  requirementId: FR-CORE-001
  title: 'Do it'
  status: in_progress
  createdAt: 2026-03-08T10:00:00Z
  updatedAt: 2026-03-08T10:00:00Z
- id: TASK-ORPHAN-001
  requirementId: FR-UNKNOWN-999
  title: 'Orphan task'
  status: open
  createdAt: 2026-03-08T10:00:00Z
  updatedAt: 2026-03-08T10:00:00Z"#;
    fs::write(&tasks_path, tasks_yaml).unwrap();

    let src_dir = temp.path().join("src");
    fs::create_dir(&src_dir).unwrap();
    fs::write(
        src_dir.join("main.rs"),
        "/// @req FR-CORE-001\nfn main() {}",
    )
    .unwrap();
    fs::write(
        src_dir.join("main_test.rs"),
        "/// @req FR-CORE-001\nfn test() {}\n/// @req FR-UNKNOWN-888\nfn orphan() {}",
    )
    .unwrap();

    let app_state = Arc::new(AppState::new(reqs_path, tasks_path, vec![src_dir]));
    let router = app(app_state);

    (router, temp)
}

/// @req FR-API-001
#[tokio::test]
async fn test_healthcheck() {
    let (app, _temp) = setup_test_app();

    let response = app
        .oneshot(
            Request::builder()
                .uri("/healthcheck")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(json["status"], "healthy");
    assert!(json.get("timestamp").is_some());
}

/// @req FR-API-005
#[tokio::test]
async fn test_scan_not_started() {
    let (app, _temp) = setup_test_app();

    let response = app
        .oneshot(Request::builder().uri("/scan").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(json["error"], "not_found");
    assert_eq!(json["message"], "No scan has been triggered yet");
}

/// @req FR-API-001
/// @req FR-API-005
#[tokio::test]
async fn test_trigger_and_get_stats() {
    let (app, _temp) = setup_test_app();

    // 1. Trigger scan
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/scan")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::ACCEPTED);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["status"], "scanning");

    // Conflict if triggered again immediately
    let res_conflict = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/scan")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res_conflict.status(), StatusCode::CONFLICT);

    tokio::time::sleep(std::time::Duration::from_millis(500)).await;

    // 2. Verify /scan is completed
    let res = app
        .clone()
        .oneshot(Request::builder().uri("/scan").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["status"], "completed");
    assert!(json.get("completedAt").is_some());

    // 3. Get /stats
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/stats")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();

    assert!(json["annotations"].get("impl").is_some());
    assert!(json["annotations"].get("test").is_some());
    assert_eq!(json["annotations"]["total"].as_u64().unwrap(), 3);
    assert_eq!(json["annotations"]["orphans"].as_u64().unwrap(), 1);

    assert_eq!(json["coverage"].as_f64().unwrap(), 50.0); // 1 out of 2 requirements covered
}

/// @req FR-API-003
#[tokio::test]
async fn test_get_requirement_detail() {
    let (app, _temp) = setup_test_app();

    let _ = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/scan")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/requirements/FR-CORE-001")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let body = res.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(json["id"], "FR-CORE-001");
    // Verify tasks and annotations are inline
    assert!(!json["tasks"].as_array().unwrap().is_empty());
    assert_eq!(json["tasks"][0]["id"], "TASK-CORE-001");
    assert_eq!(json["tasks"][0]["requirementId"], "FR-CORE-001");

    assert!(json["annotations"].as_array().unwrap().len() >= 2);
    assert_eq!(json["annotations"][0]["reqId"], "FR-CORE-001");
}

#[tokio::test]
async fn test_get_unknown_requirement() {
    let (app, _temp) = setup_test_app();

    let _ = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/scan")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;

    let res = app
        .oneshot(
            Request::builder()
                .uri("/requirements/UNKNOWN-123")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);

    let body = res.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(json["error"], "not_found");
    assert_eq!(json["message"], "Requirement 'UNKNOWN-123' not found");
}

/// @req FR-API-004
#[tokio::test]
async fn test_get_annotations_orphans_only() {
    let (app, _temp) = setup_test_app();

    let _ = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/scan")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/annotations?orphans=true")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let body = res.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    let arr = json.as_array().unwrap();

    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["reqId"], "FR-UNKNOWN-888");
}

/// @req FR-API-004
#[tokio::test]
async fn test_get_tasks_orphans_only() {
    let (app, _temp) = setup_test_app();

    let _ = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/scan")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/tasks?orphans=true")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let body = res.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    let arr = json.as_array().unwrap();

    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["id"], "TASK-ORPHAN-001");
}

/// @req FR-API-002
#[tokio::test]
async fn test_get_requirements_filtering_sorted() {
    let (app, _temp) = setup_test_app();

    let _ = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/scan")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;

    // Filter by type=FR, sort by updatedAt desc
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/requirements?type=FR&sort=updatedAt&order=desc")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let body = res.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    let arr = json.as_array().unwrap();

    // Specifically FR-CORE-001 should be here, AR-SAFE-001 should not
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["id"], "FR-CORE-001");
}

#[tokio::test]
async fn test_get_annotations_deterministic_ordering() {
    let (app, temp) = setup_test_app();

    // Add multiple annotations in the same file to test line-based ordering
    let src_dir = temp.path().join("src");
    fs::write(
        src_dir.join("main.rs"),
        "/// @req FR-CORE-001\nfn main() {}\n/// @req FR-CORE-001\nfn test() {}",
    )
    .unwrap();

    let _ = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/scan")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;

    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/annotations")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let body = res.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    let arr = json.as_array().unwrap();

    // Check specific file and line ordering
    assert_eq!(arr[0]["file"], "main.rs");
    assert_eq!(arr[0]["line"].as_u64().unwrap(), 1);
    assert_eq!(arr[1]["file"], "main.rs");
    assert_eq!(arr[1]["line"].as_u64().unwrap(), 3);
    assert_eq!(arr[2]["file"], "main_test.rs");
}
