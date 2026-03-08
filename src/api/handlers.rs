use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use chrono::Utc;
use std::collections::HashMap;
use std::sync::Arc;

use crate::api::dto::*;
use crate::api::error::AppError;
use crate::domain::engine::{
    trigger_background_scan, AppState, InternalScanState, TriggerScanResult,
};

// @req FR-API-001
pub async fn healthcheck() -> Json<HealthcheckResponse> {
    Json(HealthcheckResponse {
        status: "healthy".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        timestamp: Utc::now(),
    })
}

// @req FR-API-001
pub async fn get_stats(
    State(state): State<Arc<AppState>>,
) -> Result<Json<StatsResponse>, AppError> {
    let latest_guard = state.latest_snapshot.read().await;
    let snapshot = latest_guard.as_ref().ok_or_else(|| {
        AppError::NotFound("No scan results available. Trigger a scan first.".to_string())
    })?;

    // Accurately get the completed_at directly from the snapshot
    // This value will reliably persist even if a new scan is currently scanning or has failed.
    let last_scan_at = Some(snapshot.completed_at);

    let mut req_by_type = HashMap::new();
    for (k, v) in &snapshot.stats.req_by_type {
        req_by_type.insert(k.clone(), *v);
    }
    let mut req_by_status = HashMap::new();
    for (k, v) in &snapshot.stats.req_by_status {
        req_by_status.insert(k.clone(), *v);
    }
    let mut task_by_status = HashMap::new();
    for (k, v) in &snapshot.stats.task_by_status {
        task_by_status.insert(k.clone(), *v);
    }

    Ok(Json(StatsResponse {
        requirements: RequirementStats {
            total: snapshot.stats.req_total,
            by_type: req_by_type,
            by_status: req_by_status,
        },
        annotations: AnnotationStats {
            total: snapshot.stats.ann_total,
            impl_count: snapshot.stats.ann_impl,
            test_count: snapshot.stats.ann_test,
            orphans: snapshot.stats.ann_orphans,
        },
        tasks: TaskStats {
            total: snapshot.stats.task_total,
            by_status: task_by_status,
            orphans: snapshot.stats.task_orphans,
        },
        coverage: snapshot.stats.coverage_percent,
        last_scan_at,
    }))
}

// @req FR-API-002
pub async fn get_requirements(
    State(state): State<Arc<AppState>>,
    Query(query): Query<RequirementsQuery>,
) -> Result<Json<Vec<RequirementResponseItem>>, AppError> {
    let latest_guard = state.latest_snapshot.read().await;
    let snapshot = latest_guard
        .as_ref()
        .ok_or_else(|| AppError::NotFound("No scan results available.".to_string()))?;

    let mut results: Vec<RequirementResponseItem> = snapshot
        .requirements
        .iter()
        .filter(|r| {
            if let Some(ref t) = query.req_type {
                if &r.req_type != t {
                    return false;
                }
            }
            if let Some(ref s) = query.status {
                if snapshot.report.requirement_coverage.get(&r.id) != Some(s) {
                    return false;
                }
            }
            true
        })
        .map(|r| RequirementResponseItem {
            id: r.id.clone(),
            req_type: r.req_type.clone(),
            title: r.title.clone(),
            description: r.description.clone(),
            status: snapshot
                .report
                .requirement_coverage
                .get(&r.id)
                .cloned()
                .unwrap_or(crate::domain::models::CoverageStatus::Missing),
            created_at: r.created_at,
            updated_at: r.updated_at,
        })
        .collect();

    // Sort
    let sort_field = query.sort.unwrap_or(RequirementSortField::Id);
    let sort_dir = query.order.unwrap_or(SortDirection::Asc);

    results.sort_by(|a, b| {
        let cmp = match sort_field {
            RequirementSortField::Id => a.id.cmp(&b.id),
            RequirementSortField::UpdatedAt => a.updated_at.cmp(&b.updated_at),
        };
        match sort_dir {
            SortDirection::Asc => cmp,
            SortDirection::Desc => cmp.reverse(),
        }
    });

    Ok(Json(results))
}

// @req FR-API-003
pub async fn get_requirement_detail(
    State(state): State<Arc<AppState>>,
    Path(requirement_id): Path<String>,
) -> Result<Json<RequirementDetailResponse>, AppError> {
    let latest_guard = state.latest_snapshot.read().await;
    let snapshot = latest_guard
        .as_ref()
        .ok_or_else(|| AppError::NotFound("No scan results available.".to_string()))?;

    let req = snapshot
        .requirements
        .iter()
        .find(|r| r.id == requirement_id)
        .ok_or_else(|| AppError::NotFound(format!("Requirement '{}' not found", requirement_id)))?;

    let status = snapshot
        .report
        .requirement_coverage
        .get(&req.id)
        .cloned()
        .unwrap_or(crate::domain::models::CoverageStatus::Missing);

    let annotations: Vec<AnnotationResponseItem> = snapshot
        .annotations
        .iter()
        .filter(|a| a.req_id == requirement_id)
        .map(|a| AnnotationResponseItem {
            file: a.file.clone(),
            line: a.line,
            req_id: a.req_id.clone(),
            annotation_type: a.annotation_type.clone(),
            snippet: a.snippet.clone(),
        })
        .collect();

    let tasks: Vec<TaskResponseItem> = snapshot
        .tasks
        .iter()
        .filter(|t| t.requirement_id == requirement_id)
        .map(|t| TaskResponseItem {
            id: t.id.clone(),
            requirement_id: t.requirement_id.clone(),
            title: t.title.clone(),
            status: t.status.clone(),
            assignee: t.assignee.clone(),
            created_at: t.created_at,
            updated_at: t.updated_at,
        })
        .collect();

    Ok(Json(RequirementDetailResponse {
        id: req.id.clone(),
        req_type: req.req_type.clone(),
        title: req.title.clone(),
        description: req.description.clone(),
        status,
        created_at: req.created_at,
        updated_at: req.updated_at,
        annotations,
        tasks,
    }))
}

// @req FR-API-004
pub async fn get_annotations(
    State(state): State<Arc<AppState>>,
    Query(query): Query<AnnotationsQuery>,
) -> Result<Json<Vec<AnnotationResponseItem>>, AppError> {
    let latest_guard = state.latest_snapshot.read().await;
    let snapshot = latest_guard
        .as_ref()
        .ok_or_else(|| AppError::NotFound("No scan results available.".to_string()))?;

    // Natively sorted by file then line in the domain scanner.
    let mut results: Vec<AnnotationResponseItem> = Vec::new();

    let orphans_set: std::collections::HashSet<&str> = snapshot
        .report
        .orphan_annotations
        .iter()
        .map(|a| a.req_id.as_str())
        .collect();

    for a in &snapshot.annotations {
        if let Some(ref t) = query.annotation_type {
            if &a.annotation_type != t {
                continue;
            }
        }
        if let Some(orphans) = query.orphans {
            // Check if it's in the orphans
            let is_orphan = orphans_set.contains(a.req_id.as_str());
            if is_orphan != orphans {
                continue;
            }
        }

        results.push(AnnotationResponseItem {
            file: a.file.clone(),
            line: a.line,
            req_id: a.req_id.clone(),
            annotation_type: a.annotation_type.clone(),
            snippet: a.snippet.clone(),
        });
    }

    Ok(Json(results))
}

// @req FR-API-004
pub async fn get_tasks(
    State(state): State<Arc<AppState>>,
    Query(query): Query<TasksQuery>,
) -> Result<Json<Vec<TaskResponseItem>>, AppError> {
    let latest_guard = state.latest_snapshot.read().await;
    let snapshot = latest_guard
        .as_ref()
        .ok_or_else(|| AppError::NotFound("No scan results available.".to_string()))?;

    let orphan_ids: std::collections::HashSet<&str> = snapshot
        .report
        .orphan_tasks
        .iter()
        .map(|t| t.id.as_str())
        .collect();

    let mut results: Vec<TaskResponseItem> = snapshot
        .tasks
        .iter()
        .filter(|t| {
            if let Some(ref s) = query.status {
                if &t.status != s {
                    return false;
                }
            }
            if let Some(orphans) = query.orphans {
                let is_orphan = orphan_ids.contains(t.id.as_str());
                if is_orphan != orphans {
                    return false;
                }
            }
            true
        })
        .map(|t| TaskResponseItem {
            id: t.id.clone(),
            requirement_id: t.requirement_id.clone(),
            title: t.title.clone(),
            status: t.status.clone(),
            assignee: t.assignee.clone(),
            created_at: t.created_at,
            updated_at: t.updated_at,
        })
        .collect();

    let sort_dir = query.order.unwrap_or(SortDirection::Asc);
    results.sort_by(|a, b| {
        let cmp = a.id.cmp(&b.id);
        match sort_dir {
            SortDirection::Asc => cmp,
            SortDirection::Desc => cmp.reverse(),
        }
    });

    Ok(Json(results))
}

// @req FR-API-005
pub async fn get_scan_state(
    State(state): State<Arc<AppState>>,
) -> Result<Json<ScanStateResponse>, AppError> {
    let state_guard = state.current_state.read().await;
    let response = match &*state_guard {
        InternalScanState::NotStarted => {
            return Err(AppError::NotFound(
                "No scan has been triggered yet".to_string(),
            ));
        }
        InternalScanState::Scanning { started_at } => ScanStateResponse {
            status: ScanStatusEnum::Scanning,
            started_at: Some(*started_at),
            completed_at: None,
            duration: None,
        },
        InternalScanState::Completed {
            started_at,
            completed_at,
            duration_ms,
        } => ScanStateResponse {
            status: ScanStatusEnum::Completed,
            started_at: Some(*started_at),
            completed_at: Some(*completed_at),
            duration: Some(*duration_ms),
        },
        InternalScanState::Failed {
            started_at,
            error: _,
        } => ScanStateResponse {
            status: ScanStatusEnum::Failed,
            started_at: Some(*started_at),
            completed_at: None,
            duration: None,
        },
    };

    Ok(Json(response))
}

// @req FR-API-005
pub async fn trigger_scan(
    State(state): State<Arc<AppState>>,
) -> axum::response::Result<impl axum::response::IntoResponse, AppError> {
    let res = trigger_background_scan(state.clone()).await;

    match res {
        TriggerScanResult::Started => {
            // Read immediately to return proper payload
            let st = get_scan_state(State(state)).await?;
            Ok((StatusCode::ACCEPTED, st))
        }
        TriggerScanResult::AlreadyRunning => Err(AppError::Conflict(
            "Scan is already actively running.".to_string(),
        )),
    }
}
