use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use std::io::ErrorKind;

#[derive(Debug)]
pub enum AppError {
    NotFound(String),
    BadRequest(String),
    Conflict(String),
    Internal(String),
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
    message: String,
}

// @req AR-SAFE-001
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_type, message) = match self {
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, "not_found", msg),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, "bad_request", msg),
            AppError::Conflict(msg) => (StatusCode::CONFLICT, "conflict", msg),
            AppError::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, "internal_error", msg),
        };

        let body = Json(ErrorResponse {
            error: error_type.to_string(),
            message,
        });

        (status, body).into_response()
    }
}

// Convert native io errors into our AppError smartly
impl From<std::io::Error> for AppError {
    fn from(err: std::io::Error) -> Self {
        match err.kind() {
            ErrorKind::NotFound => {
                AppError::NotFound(format!("File or directory not found: {}", err))
            }
            ErrorKind::PermissionDenied => {
                AppError::BadRequest(format!("Permission denied: {}", err))
            }
            _ => AppError::Internal(format!("I/O Error: {}", err)),
        }
    }
}

// Convert YAML serde errors structurally into BadRequest instead of 422
impl From<serde_yaml::Error> for AppError {
    fn from(err: serde_yaml::Error) -> Self {
        AppError::BadRequest(format!("YAML Parsing Error: {}", err))
    }
}

// Convert DomainError to AppError
use crate::domain::error::DomainError;

impl From<DomainError> for AppError {
    fn from(err: DomainError) -> Self {
        match err {
            DomainError::ConfigNotFound(msg) => AppError::NotFound(msg),
            DomainError::ConfigParseError(msg) => AppError::BadRequest(msg),
            DomainError::IoError(msg) => AppError::Internal(msg),
        }
    }
}
