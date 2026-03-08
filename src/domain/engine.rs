use chrono::{DateTime, Utc};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::domain::coverage::{calculate_coverage, calculate_stats, CoverageReport, StatsSummary};
use crate::domain::error::DomainError;
use crate::domain::models::{Annotation, Requirement, Task};
use crate::parser::config::{load_requirements, load_tasks};
use crate::parser::scanner::scan_directory;

/// A stable snapshot of a fully completed codebase scan.
#[derive(Clone)]
pub struct ScanResultSnapshot {
    pub requirements: Vec<Requirement>,
    pub tasks: Vec<Task>,
    pub annotations: Vec<Annotation>,
    pub report: CoverageReport,
    pub stats: StatsSummary,
    // Execution metadata is kept separate from domain aggregates (Traceability Phase 6 rules)
    pub duration_ms: u64,
    pub completed_at: DateTime<Utc>,
}

#[derive(Clone, Debug)]
pub enum InternalScanState {
    NotStarted,
    Scanning {
        started_at: DateTime<Utc>,
    },
    Completed {
        started_at: DateTime<Utc>,
        completed_at: DateTime<Utc>,
        duration_ms: u64,
    },
    Failed {
        started_at: DateTime<Utc>,
        error: DomainError,
    },
}

pub struct AppState {
    pub current_state: RwLock<InternalScanState>,
    pub latest_snapshot: RwLock<Option<Arc<ScanResultSnapshot>>>,
    pub config_path_requirements: PathBuf,
    pub config_path_tasks: PathBuf,
    // The roots to scan, e.g., ["src", "tests"]
    pub scan_roots: Vec<PathBuf>,
}

impl AppState {
    pub fn new(reqs_path: PathBuf, tasks_path: PathBuf, scan_roots: Vec<PathBuf>) -> Self {
        Self {
            current_state: RwLock::new(InternalScanState::NotStarted),
            latest_snapshot: RwLock::new(None),
            config_path_requirements: reqs_path,
            config_path_tasks: tasks_path,
            scan_roots,
        }
    }
}

pub enum TriggerScanResult {
    Started,
    AlreadyRunning,
}

/// Discovers files across multiple source roots and merges them
// @req FR-SCAN-001
pub fn scan_multiple_directories(roots: &[PathBuf]) -> Vec<Annotation> {
    let mut all_annotations = Vec::new();

    // In a multi-root setup, we want stable relative paths.
    // If the root is absolute, paths will be absolute.
    // If relative, paths remain relative to where the binary was run.
    for root in roots {
        let mut partial = scan_directory(root);
        all_annotations.append(&mut partial);
    }

    // Sort combined results deterministically (file then line)
    all_annotations.sort_by(|a, b| a.file.cmp(&b.file).then(a.line.cmp(&b.line)));

    // De-duplicate if the same file is resolved by different paths (e.g. "." and "./tests")
    all_annotations.dedup_by(|a, b| a.file == b.file && a.line == b.line && a.req_id == b.req_id);

    all_annotations
}

/// The core pure orchestration function. Multiple roots natively supported here.
// @req FR-SCAN-001
// @req FR-CORE-001
// @req FR-CORE-002
// @req FR-ANALYTICS-001
pub fn execute_scan_pass(
    reqs_path: &Path,
    tasks_path: &Path,
    source_roots: &[PathBuf],
) -> Result<ScanResultSnapshot, DomainError> {
    let started_at = Utc::now();

    // 1. Load configs
    let requirements = load_requirements(reqs_path)?;
    let tasks = load_tasks(tasks_path)?;

    // 2. Discover & Parse Annotations across all provided roots (--source and --tests)
    let annotations = scan_multiple_directories(source_roots);

    // 3. Compute domain logic aggregations
    let report = calculate_coverage(&requirements, &tasks, &annotations);
    let stats = calculate_stats(&requirements, &tasks, &annotations, &report);

    let completed_at = Utc::now();
    let duration_ms = (completed_at - started_at).num_milliseconds() as u64;

    Ok(ScanResultSnapshot {
        requirements,
        tasks,
        annotations,
        report,
        stats,
        duration_ms,
        completed_at,
    })
}

/// Starts an async blocking pass and explicitly mutates state transitions for success/fail.
// @req FR-API-005
pub async fn trigger_background_scan(app_state: Arc<AppState>) -> TriggerScanResult {
    let mut state_guard = app_state.current_state.write().await;

    if let InternalScanState::Scanning { .. } = *state_guard {
        return TriggerScanResult::AlreadyRunning;
    }

    let started_at = Utc::now();
    *state_guard = InternalScanState::Scanning { started_at };
    drop(state_guard);

    let reqs_path = app_state.config_path_requirements.clone();
    let tasks_path = app_state.config_path_tasks.clone();
    let source_roots = app_state.scan_roots.clone();

    let state_ref = Arc::clone(&app_state);

    tokio::task::spawn_blocking(move || {
        let result = execute_scan_pass(&reqs_path, &tasks_path, &source_roots);
        let completed_at = Utc::now();
        let duration_ms = (completed_at - started_at).num_milliseconds() as u64;

        let handle = tokio::runtime::Handle::current();
        handle.spawn(async move {
            let mut final_state_guard = state_ref.current_state.write().await;

            match result {
                Ok(snapshot) => {
                    let mut latest_guard = state_ref.latest_snapshot.write().await;
                    *latest_guard = Some(Arc::new(snapshot));
                    *final_state_guard = InternalScanState::Completed {
                        started_at,
                        completed_at,
                        duration_ms,
                    };
                }
                Err(e) => {
                    *final_state_guard = InternalScanState::Failed {
                        started_at,
                        error: e,
                    };
                }
            }
        });
    });

    TriggerScanResult::Started
}
