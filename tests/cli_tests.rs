/// @req FR-CLI-001
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

/// @req FR-CLI-001
#[test]
fn test_cli_successful_scan() {
    let temp = TempDir::new().unwrap();
    let reqs_path = temp.path().join("requirements.yaml");
    let reqs_yaml = r#"- id: FR-CORE-001
  type: FR
  title: Requirements Ingestion
  description: Test description
  createdAt: 2026-03-08T14:22:33Z
  updatedAt: 2026-03-08T14:22:33Z"#;
    fs::write(&reqs_path, reqs_yaml).unwrap();

    let tasks_path = temp.path().join("tasks.yaml");
    let tasks_yaml = r#"- id: TASK-CORE-001
  requirementId: FR-CORE-001
  title: Implement YAML parsing
  status: in_progress
  createdAt: 2026-03-08T14:22:33Z
  updatedAt: 2026-03-08T14:22:33Z"#;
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
        "/// @req FR-CORE-001\nfn test() {}",
    )
    .unwrap();

    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("sdd-coverage");
    cmd.arg("scan")
        .arg("--requirements")
        .arg(&reqs_path)
        .arg("--tasks")
        .arg(&tasks_path)
        .arg("--source")
        .arg(&src_dir);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Coverage: 100.00%"));
}

/// @req FR-CLI-001
#[test]
fn test_cli_strict_mode_failure() {
    let temp = TempDir::new().unwrap();
    let reqs_path = temp.path().join("requirements.yaml");
    let reqs_yaml = r#"- id: FR-CORE-001
  type: FR
  title: Requirements Ingestion
  description: Test description
  createdAt: 2026-03-08T14:22:33Z
  updatedAt: 2026-03-08T14:22:33Z"#;
    fs::write(&reqs_path, reqs_yaml).unwrap();

    let tasks_path = temp.path().join("tasks.yaml");
    fs::write(&tasks_path, "[]").unwrap();

    let src_dir = temp.path().join("src");
    fs::create_dir(&src_dir).unwrap();
    // Orphan annotation using a non-existent ID
    fs::write(
        src_dir.join("main.rs"),
        "/// @req FR-UNKNOWN-001\nfn main() {}",
    )
    .unwrap();

    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("sdd-coverage");
    cmd.arg("scan")
        .arg("--requirements")
        .arg(&reqs_path)
        .arg("--tasks")
        .arg(&tasks_path)
        .arg("--source")
        .arg(&src_dir)
        .arg("--strict");

    // Must fail due to orphan + unconnected requirement
    cmd.assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains(
            "[STRICT MODE] Failure: Traceability is incomplete.",
        ));
}

/// @req FR-CLI-001
#[test]
fn test_cli_tests_root() {
    let temp = TempDir::new().unwrap();
    let reqs_path = temp.path().join("requirements.yaml");
    let reqs_yaml = r#"- id: FR-CORE-001
  type: FR
  title: Requirements Ingestion
  description: Test description
  createdAt: 2026-03-08T14:22:33Z
  updatedAt: 2026-03-08T14:22:33Z"#;
    fs::write(&reqs_path, reqs_yaml).unwrap();

    let tasks_path = temp.path().join("tasks.yaml");
    fs::write(&tasks_path, "[]").unwrap();

    let src_dir = temp.path().join("src");
    fs::create_dir(&src_dir).unwrap();
    fs::write(
        src_dir.join("main.rs"),
        "/// @req FR-CORE-001\nfn main() {}",
    )
    .unwrap();

    let test_dir = temp.path().join("tests");
    fs::create_dir(&test_dir).unwrap();
    // The CLI should scan this too
    fs::write(
        test_dir.join("my_test.rs"),
        "/// @req FR-CORE-001\nfn test() {}",
    )
    .unwrap();

    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("sdd-coverage");
    cmd.arg("scan")
        .arg("--requirements")
        .arg(&reqs_path)
        .arg("--tasks")
        .arg(&tasks_path)
        .arg("--source")
        .arg(&src_dir)
        .arg("--tests")
        .arg(&test_dir);

    cmd.assert()
        .success()
        // Should find 2 annotations (one from source, one from tests)
        .stdout(predicate::str::contains(
            "Annotations: 2 (Impl: 1, Test: 1)",
        ));
}
