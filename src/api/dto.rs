use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::domain::models::{AnnotationType, CoverageStatus, RequirementType, TaskStatus};

// --- API RESPONSE DTOs ---

#[derive(Debug, Serialize)]
pub struct HealthcheckResponse {
    pub status: String,
    pub version: String,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct RequirementResponseItem {
    pub id: String,
    #[serde(rename = "type")]
    pub req_type: RequirementType,
    pub title: String,
    pub description: String,
    pub status: CoverageStatus,
    #[serde(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[serde(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct RequirementDetailResponse {
    pub id: String,
    #[serde(rename = "type")]
    pub req_type: RequirementType,
    pub title: String,
    pub description: String,
    pub status: CoverageStatus,
    #[serde(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[serde(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
    pub annotations: Vec<AnnotationResponseItem>,
    pub tasks: Vec<TaskResponseItem>,
}

#[derive(Debug, Serialize)]
pub struct AnnotationResponseItem {
    pub file: String,
    pub line: usize,
    #[serde(rename = "reqId")]
    pub req_id: String,
    #[serde(rename = "type")]
    pub annotation_type: AnnotationType,
    pub snippet: String,
}

#[derive(Debug, Serialize)]
pub struct TaskResponseItem {
    pub id: String,
    #[serde(rename = "requirementId")]
    pub requirement_id: String,
    pub title: String,
    pub status: TaskStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assignee: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[serde(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
}

// --- API STATS DTOs ---

#[derive(Debug, Serialize)]
pub struct StatsResponse {
    pub requirements: RequirementStats,
    pub annotations: AnnotationStats,
    pub tasks: TaskStats,
    pub coverage: f64,
    #[serde(rename = "lastScanAt")]
    pub last_scan_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
pub struct RequirementStats {
    pub total: usize,
    #[serde(rename = "byType")]
    pub by_type: HashMap<RequirementType, usize>,
    #[serde(rename = "byStatus")]
    pub by_status: HashMap<CoverageStatus, usize>,
}

#[derive(Debug, Serialize)]
pub struct AnnotationStats {
    pub total: usize,
    #[serde(rename = "impl")]
    pub impl_count: usize,
    #[serde(rename = "test")]
    pub test_count: usize,
    pub orphans: usize,
}

#[derive(Debug, Serialize)]
pub struct TaskStats {
    pub total: usize,
    #[serde(rename = "byStatus")]
    pub by_status: HashMap<TaskStatus, usize>,
    pub orphans: usize,
}

// --- SCAN DTOs ---

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScanStatusEnum {
    Scanning,
    Completed,
    Failed,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ScanStateResponse {
    pub status: ScanStatusEnum,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<u64>,
}

// --- QUERY PARAMS DTOs ---

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SortDirection {
    Asc,
    Desc,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RequirementSortField {
    Id,
    UpdatedAt,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TaskSortField {
    Id,
}

#[derive(Debug, Deserialize)]
pub struct RequirementsQuery {
    #[serde(rename = "type")]
    pub req_type: Option<RequirementType>,
    pub status: Option<CoverageStatus>,
    pub sort: Option<RequirementSortField>,
    pub order: Option<SortDirection>,
}

#[derive(Debug, Deserialize)]
pub struct AnnotationsQuery {
    #[serde(rename = "type")]
    pub annotation_type: Option<AnnotationType>,
    pub orphans: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct TasksQuery {
    pub status: Option<TaskStatus>,
    pub orphans: Option<bool>,
    pub sort: Option<TaskSortField>,
    pub order: Option<SortDirection>,
}
