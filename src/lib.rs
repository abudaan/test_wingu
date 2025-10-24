mod error;
mod log;
mod parse_request;

use axum::{
    body::Body,
    http::{Request, Response, StatusCode},
};
// use serde::Deserialize;

pub async fn handle(req: Request<Body>) -> Response<Body> {
    log::log("notice", "handler triggered".to_string());

    let body = match parse_request::parse(req).await {
        Ok(body) => body,
        Err(err) => {
            let msg = format!("[github] {}", err);
            log::log("error", msg.to_owned());
            return error::build_response(msg);
        }
    };

    Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "text/plain")
        .body(Body::from(body))
        .unwrap()
}
