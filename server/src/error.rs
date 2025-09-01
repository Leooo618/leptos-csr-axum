use axum::{http::StatusCode, response::IntoResponse};

#[derive(Debug, Clone)]
pub struct Error {
    pub status_code: StatusCode,
    pub message: String,
}

pub type R<T> = Result<T, Error>;

impl<E: std::error::Error> From<E> for Error {
    fn from(value: E) -> Self {
        Self {
            status_code: StatusCode::INTERNAL_SERVER_ERROR,
            message: value.to_string(),
        }
    }
}

pub fn bad_request(message: &str) -> Error {
    Error {
        status_code: StatusCode::BAD_REQUEST,
        message: message.to_string(),
    }
}

pub fn internal_server_error(message: &str) -> Error {
    Error {
        status_code: StatusCode::INTERNAL_SERVER_ERROR,
        message: message.to_string(),
    }
}

impl IntoResponse for Error {
    fn into_response(self) -> axum::response::Response {
        (self.status_code, self.message).into_response()
    }
}
