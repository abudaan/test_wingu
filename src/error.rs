use axum::{body::Body, response::Response};
use http::StatusCode;

// Just to make types easier to read
pub type ErrorString = String;

/// Return an error response
pub fn build_response(message: String) -> Response<Body> {
    Response::builder()
        .status(StatusCode::BAD_REQUEST)
        .header("Content-Type", "text/plain")
        .body(Body::from(message))
        .unwrap()
}
