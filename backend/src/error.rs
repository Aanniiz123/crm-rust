
use axum::{http::StatusCode, response::{IntoResponse, Response}, Json};

use serde_json::json;


// one error for the whole api
#[derive(Debug)]
pub enum ApiError {
    // 400
    BadRequest(String),
    // 401
    Unauthorized(String),
    // 403
    Forbidden(String),
    // 404
    NotFound(&'static str),
    // 500
    InternalServerError(String),
    // 409
    Conflict(String),
    // 500
    Internal(String),
    // 403
    ForbiddenError(String),
}

pub type ApiResult<T> = Result<T, ApiError>;

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            ApiError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            ApiError::Unauthorized(msg) => (StatusCode::UNAUTHORIZED, msg),
            ApiError::Forbidden(msg) => (StatusCode::FORBIDDEN, msg),
            ApiError::NotFound(msg) => (StatusCode::NOT_FOUND, msg.to_string()),
            ApiError::InternalServerError(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
            ApiError::Conflict(msg) => (StatusCode::CONFLICT, msg),
            ApiError::Internal(msg) => {
                tracing::error!("Internal server error: {}", msg);
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error".to_string())
            },
            ApiError::ForbiddenError(msg) => (StatusCode::FORBIDDEN, msg),
        };

        let body = Json(json!({"error": message,}));

        (status, body).into_response()
    }
}

// sql error
impl From<sqlx::Error> for ApiError {
    fn from(err: sqlx::Error) -> Self {
        match err {
            // row not found
            sqlx::Error::RowNotFound => ApiError::NotFound("Resource not found"),
            
            // breaking the unique constraint
            sqlx::Error::Database(db) => if db.is_unique_violation() {
                ApiError::Conflict("Resource already exists".to_string())
            } else {
                ApiError::InternalServerError(format!("Database error: {}", db.message())) }

            // breaking the check rule 400
            sqlx::Error::Database(db) => if db.is_check_violation() {
                ApiError::BadRequest(format!("invalid input: {}", db.message()))
            } else {
                ApiError::InternalServerError(format!("Database error: {}", db.message())) }

            // other errors 500
            _ => ApiError::InternalServerError(format!("Database error: {}", err)),
            
        }
    }
}





pub fn one_of(values: &[&str], allowed: &str, field: &str) -> ApiResult<()> {
    if values.contains(&allowed) {
        Ok(())
    } else {
        Err(ApiError::BadRequest(format!(
            "field {}: must be one of: {}.",
            field,
            values.join(", ")
        )))
    }
}


pub fn required(value: &str, field: &str) -> ApiResult<()> {
    if value.trim().is_empty() {
        Err(ApiError::BadRequest(format!(
            "field {}: cannot be empty.",
            field
        )))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod test{
    use super::*;

    #[test]

    // blank text should be rejeted
    fn blank_text_should_be_rejected() {
        assert!(required(" ", "Name").is_err());
        assert!(required("Anish", "Name").is_ok());

    }

    // only the listed values should be accepted
    #[test]
    fn only_the_listed_values_should_be_accepted() {
        assert!(one_of(&["Option1", "Option2"], "Option1", "Field").is_ok());
        assert!(one_of(&["Option1", "Option2"], "Option3", "Field").is_err());
    }
}