use std::collections::{HashMap, HashSet};

use crate::domain::models::{
    Annotation, AnnotationType, CoverageStatus, Requirement, RequirementType, Task, TaskStatus,
};

#[derive(Clone)]
pub struct CoverageReport {
    pub requirement_coverage: HashMap<String, CoverageStatus>,
    pub orphan_annotations: Vec<Annotation>,
    pub orphan_tasks: Vec<Task>,
}

#[derive(Clone)]
pub struct StatsSummary {
    pub req_total: usize,
    pub req_by_type: HashMap<RequirementType, usize>,
    pub req_by_status: HashMap<CoverageStatus, usize>,
    pub ann_total: usize,
    pub ann_impl: usize,
    pub ann_test: usize,
    pub ann_orphans: usize,
    pub task_total: usize,
    pub task_by_status: HashMap<TaskStatus, usize>,
    pub task_orphans: usize,
    pub coverage_percent: f64,
}

// @req FR-ANALYTICS-001
pub fn calculate_coverage(
    requirements: &[Requirement],
    tasks: &[Task],
    annotations: &[Annotation],
) -> CoverageReport {
    let valid_req_ids: HashSet<&str> = requirements.iter().map(|r| r.id.as_str()).collect();

    let mut req_impls: HashSet<&str> = HashSet::new();
    let mut req_tests: HashSet<&str> = HashSet::new();
    let mut orphan_annotations = Vec::new();

    for ann in annotations {
        if !valid_req_ids.contains(ann.req_id.as_str()) {
            orphan_annotations.push(ann.clone());
        } else {
            match ann.annotation_type {
                AnnotationType::Impl => {
                    req_impls.insert(&ann.req_id);
                }
                AnnotationType::Test => {
                    req_tests.insert(&ann.req_id);
                }
            }
        }
    }

    let mut requirement_coverage = HashMap::new();
    for req in requirements {
        let has_impl = req_impls.contains(req.id.as_str());
        let has_test = req_tests.contains(req.id.as_str());

        let status = match (has_impl, has_test) {
            (true, true) => CoverageStatus::Covered,
            (true, false) => CoverageStatus::Partial,
            _ => CoverageStatus::Missing,
        };
        requirement_coverage.insert(req.id.clone(), status);
    }

    let orphan_tasks: Vec<Task> = tasks
        .iter()
        .filter(|t| !valid_req_ids.contains(t.requirement_id.as_str()))
        .cloned()
        .collect();

    CoverageReport {
        requirement_coverage,
        orphan_annotations,
        orphan_tasks,
    }
}

// @req FR-ANALYTICS-001
pub fn calculate_stats(
    requirements: &[Requirement],
    tasks: &[Task],
    annotations: &[Annotation],
    report: &CoverageReport,
) -> StatsSummary {
    let mut req_by_type = HashMap::new();
    let mut req_by_status = HashMap::new();

    req_by_type.insert(RequirementType::FR, 0);
    req_by_type.insert(RequirementType::AR, 0);

    req_by_status.insert(CoverageStatus::Covered, 0);
    req_by_status.insert(CoverageStatus::Partial, 0);
    req_by_status.insert(CoverageStatus::Missing, 0);

    for req in requirements {
        *req_by_type.entry(req.req_type.clone()).or_insert(0) += 1;
        if let Some(status) = report.requirement_coverage.get(&req.id) {
            *req_by_status.entry(status.clone()).or_insert(0) += 1;
        }
    }

    let ann_impl = annotations
        .iter()
        .filter(|a| matches!(a.annotation_type, AnnotationType::Impl))
        .count();
    let ann_test = annotations
        .iter()
        .filter(|a| matches!(a.annotation_type, AnnotationType::Test))
        .count();

    let mut task_by_status = HashMap::new();
    task_by_status.insert(TaskStatus::Open, 0);
    task_by_status.insert(TaskStatus::InProgress, 0);
    task_by_status.insert(TaskStatus::Done, 0);

    for t in tasks {
        *task_by_status.entry(t.status.clone()).or_insert(0) += 1;
    }

    let covered_count = req_by_status
        .get(&CoverageStatus::Covered)
        .copied()
        .unwrap_or(0);

    let coverage_percent = if requirements.is_empty() {
        100.0
    } else {
        (covered_count as f64 / requirements.len() as f64) * 100.0
    };

    StatsSummary {
        req_total: requirements.len(),
        req_by_type,
        req_by_status,
        ann_total: annotations.len(),
        ann_impl,
        ann_test,
        ann_orphans: report.orphan_annotations.len(),
        task_total: tasks.len(),
        task_by_status,
        task_orphans: report.orphan_tasks.len(),
        coverage_percent,
    }
}
