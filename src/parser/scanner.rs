use std::fs;
use std::path::Path;
use walkdir::WalkDir;

use crate::domain::models::{Annotation, AnnotationType};

// @req FR-SCAN-001
pub fn scan_directory<P: AsRef<Path>>(root: P) -> Vec<Annotation> {
    let root_path = root.as_ref();
    let mut annotations = Vec::new();

    for entry in WalkDir::new(root_path).into_iter().filter_map(Result::ok) {
        let path = entry.path();
        if path.is_file() {
            if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
                let allowed_prefix = match ext {
                    "rs" | "ts" | "js" | "dart" | "go" => Some("//"),
                    "py" => Some("#"),
                    _ => None,
                };

                if let Some(expected_prefix) = allowed_prefix {
                    let file_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
                    // @req FR-SCAN-003
                    let is_test = file_name.starts_with("test_")
                        || file_name.contains("_test.")
                        || file_name.contains(".test.");

                    let ann_type = if is_test {
                        AnnotationType::Test
                    } else {
                        AnnotationType::Impl
                    };

                    // Intentionally ignore unreadable files safely
                    if let Ok(content) = fs::read_to_string(path) {
                        for (line_idx, line) in content.lines().enumerate() {
                            // Find comment prefix safely
                            if let Some(comment_idx) = line.find(expected_prefix) {
                                let after_comment = &line[comment_idx + expected_prefix.len()..];
                                // @req FR-SCAN-002
                                if let Some(req_idx) = after_comment.find("@req") {
                                    let after_req = &after_comment[req_idx + 4..];
                                    // Make sure it has a boundary and then an ID
                                    if after_req.starts_with(char::is_whitespace) {
                                        let req_id =
                                            after_req.split_whitespace().next().unwrap_or("");
                                        // Validate minimal ID charset
                                        if !req_id.is_empty()
                                            && req_id
                                                .chars()
                                                .all(|c| c.is_alphanumeric() || c == '-')
                                        {
                                            let display_path = match path.strip_prefix(root_path) {
                                                Ok(rel) => rel.to_string_lossy().to_string(),
                                                Err(_) => path.to_string_lossy().to_string(),
                                            };

                                            annotations.push(Annotation {
                                                file: display_path,
                                                line: line_idx + 1,
                                                req_id: req_id.to_string(),
                                                annotation_type: ann_type.clone(),
                                                snippet: line.trim().to_string(),
                                            });
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // @req FR-ANALYTICS-001
    // Deterministic sort: by file path, then line number
    annotations.sort_by(|a, b| a.file.cmp(&b.file).then(a.line.cmp(&b.line)));

    annotations
}
