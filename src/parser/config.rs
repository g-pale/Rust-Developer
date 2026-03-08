use crate::domain::error::DomainError;
use crate::domain::models::{Requirement, Task};
use std::path::Path;

// @req FR-CORE-001
pub fn load_requirements(path: &Path) -> Result<Vec<Requirement>, DomainError> {
    if !path.exists() {
        return Err(DomainError::ConfigNotFound(format!(
            "Requirements file missing at {}",
            path.display()
        )));
    }
    let content = std::fs::read_to_string(path)
        .map_err(|e| DomainError::IoError(format!("Failed to read requirements YAML: {}", e)))?;

    let reqs: Vec<Requirement> = serde_yaml::from_str(&content).map_err(|e| {
        DomainError::ConfigParseError(format!("Malformed requirements.yaml: {}", e))
    })?;

    if reqs.is_empty() {
        return Err(DomainError::ConfigParseError(
            "requirements.yaml is empty".to_string(),
        ));
    }

    Ok(reqs)
}

// @req FR-CORE-002
pub fn load_tasks(path: &Path) -> Result<Vec<Task>, DomainError> {
    if !path.exists() {
        return Err(DomainError::ConfigNotFound(format!(
            "Tasks file missing at {}",
            path.display()
        )));
    }
    let content = std::fs::read_to_string(path)
        .map_err(|e| DomainError::IoError(format!("Failed to read tasks YAML: {}", e)))?;

    let tasks: Vec<Task> = serde_yaml::from_str(&content)
        .map_err(|e| DomainError::ConfigParseError(format!("Malformed tasks.yaml: {}", e)))?;

    Ok(tasks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    /// @req FR-CORE-001
    #[test]
    fn test_parse_valid_requirements() {
        let yaml = r#"
- id: "FR-SCAN-001"
  type: "FR"
  title: "Test"
  description: "Desc"
  createdAt: "2026-03-08T10:00:00Z"
  updatedAt: "2026-03-08T10:00:00Z"
"#;
        let mut file = NamedTempFile::new().unwrap();
        file.write_all(yaml.as_bytes()).unwrap();

        let reqs = load_requirements(file.path()).unwrap();
        assert_eq!(reqs.len(), 1);
        assert_eq!(reqs[0].id, "FR-SCAN-001");
    }

    #[test]
    fn test_parse_missing_fields_fails() {
        let yaml = r#"
- id: "FR-SCAN-001"
"#;
        let mut file = NamedTempFile::new().unwrap();
        file.write_all(yaml.as_bytes()).unwrap();

        let result = load_requirements(file.path());
        assert!(result.is_err());
        match result {
            Err(DomainError::ConfigParseError(msg)) => assert!(msg.contains("missing field")),
            _ => panic!("Expected ValidationError"),
        }
    }
}
