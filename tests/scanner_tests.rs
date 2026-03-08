/// @req FR-SCAN-001
/// @req FR-SCAN-002
/// @req FR-SCAN-003
/// @req FR-ANALYTICS-001
use std::fs;
use tempfile::TempDir;

use chrono::Utc;
use sdd_coverage::domain::coverage::{calculate_coverage, calculate_stats};
use sdd_coverage::domain::models::{
    AnnotationType, CoverageStatus, Requirement, RequirementType, Task, TaskStatus,
};
use sdd_coverage::parser::scanner::scan_directory;

fn create_mock_requirement(id: &str) -> Requirement {
    Requirement {
        id: id.to_string(),
        req_type: RequirementType::FR,
        title: "Test".to_string(),
        description: "Desc".to_string(),
        created_at: Utc::now(),
        updated_at: Utc::now(),
    }
}

fn create_mock_task(id: &str, req_id: &str) -> Task {
    Task {
        id: id.to_string(),
        requirement_id: req_id.to_string(),
        title: "Test task".to_string(),
        status: TaskStatus::Open,
        assignee: None,
        created_at: Utc::now(),
        updated_at: Utc::now(),
    }
}

/// @req FR-SCAN-001
/// @req FR-SCAN-002
#[test]
fn test_supported_languages_and_comments() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();

    // Valid forms
    fs::write(root.join("code.rs"), "// @req REQ-001\n").unwrap();
    fs::write(root.join("code.ts"), "// @req REQ-001\n").unwrap();
    fs::write(root.join("code.js"), "// @req REQ-001\n").unwrap();
    fs::write(root.join("code.go"), "// @req REQ-001\n").unwrap();
    fs::write(root.join("code.dart"), "// @req REQ-001\n").unwrap();
    fs::write(root.join("script.py"), "# @req REQ-001\n").unwrap();

    // Invalid language-comment mismatches
    fs::write(root.join("invalid.py"), "// @req REQ-001\n").unwrap(); // wrong py comment
    fs::write(root.join("invalid.rs"), "# @req REQ-001\n").unwrap(); // wrong rs comment

    let annotations = scan_directory(root);
    assert_eq!(
        annotations.len(),
        6,
        "Should only pick up valid comment formats for languages"
    );

    assert!(annotations.iter().all(|a| a.req_id == "REQ-001"));
}

/// @req FR-SCAN-001
#[test]
fn test_unsupported_extensions_ignored() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();

    fs::write(root.join("code.java"), "// @req REQ-001\n").unwrap();
    fs::write(root.join("code.cpp"), "// @req REQ-001\n").unwrap();
    fs::write(root.join("readme.md"), "// @req REQ-001\n").unwrap();

    let annotations = scan_directory(root);
    assert!(
        annotations.is_empty(),
        "Unsupported extensions must be completely ignored"
    );
}

/// @req FR-SCAN-003
#[test]
fn test_classification_by_filename() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();

    fs::write(root.join("test_utils.rs"), "// @req REQ-01\n").unwrap();
    fs::write(root.join("main.test.ts"), "// @req REQ-01\n").unwrap();
    fs::write(root.join("backend_test.go"), "// @req REQ-01\n").unwrap();
    fs::write(root.join("impl.rs"), "// @req REQ-02\n").unwrap();

    let annotations = scan_directory(root);
    assert_eq!(annotations.len(), 4);

    let test_utils = annotations
        .iter()
        .find(|a| a.file == "test_utils.rs")
        .unwrap();
    assert_eq!(test_utils.annotation_type, AnnotationType::Test);

    let main_test = annotations
        .iter()
        .find(|a| a.file == "main.test.ts")
        .unwrap();
    assert_eq!(main_test.annotation_type, AnnotationType::Test);

    let backend_test = annotations
        .iter()
        .find(|a| a.file == "backend_test.go")
        .unwrap();
    assert_eq!(backend_test.annotation_type, AnnotationType::Test);

    let impl_rs = annotations.iter().find(|a| a.file == "impl.rs").unwrap();
    assert_eq!(impl_rs.annotation_type, AnnotationType::Impl);
}

/// @req FR-SCAN-001
/// @req FR-ANALYTICS-001
#[test]
fn test_nested_directories_and_sorting() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();

    fs::create_dir_all(root.join("src/api/nested")).unwrap();
    fs::write(root.join("z.rs"), "// @req Z-1\n").unwrap();
    fs::write(root.join("a.rs"), "// @req A-1\n").unwrap();
    fs::write(
        root.join("src/api/nested/b.rs"),
        "// @req B-1\n// @req B-2\n",
    )
    .unwrap();

    let annotations = scan_directory(root);
    assert_eq!(annotations.len(), 4);

    // Should be sorted by file then line: a.rs, src/api/nested/b.rs (line 1), src/api/nested/b.rs (line 2), z.rs
    assert_eq!(annotations[0].file, "a.rs");
    assert_eq!(annotations[1].file, "src/api/nested/b.rs");
    assert_eq!(annotations[1].line, 1);
    assert_eq!(annotations[2].file, "src/api/nested/b.rs");
    assert_eq!(annotations[2].line, 2);
    assert_eq!(annotations[3].file, "z.rs");
}

/// @req FR-ANALYTICS-001
#[test]
fn test_coverage_and_orphans() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();

    fs::write(root.join("main.rs"), "// @req REQ-1\n// @req REQ-ORPHAN\n").unwrap();
    fs::write(root.join("main_test.rs"), "// @req REQ-1\n").unwrap(); // REQ-1 becomes covered
    fs::write(root.join("other.rs"), "// @req REQ-2\n").unwrap(); // REQ-2 becomes partial

    let annotations = scan_directory(root);

    let requirements = vec![
        create_mock_requirement("REQ-1"),
        create_mock_requirement("REQ-2"),
        create_mock_requirement("REQ-3"), // missing
    ];

    let tasks = vec![
        create_mock_task("T-1", "REQ-1"),
        create_mock_task("T-2", "REQ-UNKNOWN"), // orphan task
    ];

    let report = calculate_coverage(&requirements, &tasks, &annotations);

    assert_eq!(
        report.requirement_coverage.get("REQ-1"),
        Some(&CoverageStatus::Covered)
    );
    assert_eq!(
        report.requirement_coverage.get("REQ-2"),
        Some(&CoverageStatus::Partial)
    );
    assert_eq!(
        report.requirement_coverage.get("REQ-3"),
        Some(&CoverageStatus::Missing)
    );

    assert_eq!(report.orphan_annotations.len(), 1);
    assert_eq!(report.orphan_annotations[0].req_id, "REQ-ORPHAN");

    assert_eq!(report.orphan_tasks.len(), 1);
    assert_eq!(report.orphan_tasks[0].id, "T-2");

    let stats = calculate_stats(&requirements, &tasks, &annotations, &report);
    assert_eq!(stats.coverage_percent, 33.33333333333333);
    assert_eq!(stats.ann_impl, 3); // main.rs x2, other.rs x1
    assert_eq!(stats.ann_test, 1); // main_test.rs x1
}

/// @req FR-ANALYTICS-001
#[test]
fn test_empty_requirements_stats() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::write(root.join("main.rs"), "// @req REQ-1\n").unwrap(); // Orphan

    let annotations = scan_directory(root);
    let requirements = vec![];
    let tasks = vec![];

    let report = calculate_coverage(&requirements, &tasks, &annotations);
    let stats = calculate_stats(&requirements, &tasks, &annotations, &report);

    // Implementation decision: When `requirements.yaml` is completely empty,
    // `coverage_percent` returns 100.0 instead of NaN or panicking (0/0 ratio).
    // This is not strictly documented in the YAML specs but serves as a safe base-case.
    assert_eq!(stats.coverage_percent, 100.0);
    assert_eq!(stats.ann_orphans, 1);
}
