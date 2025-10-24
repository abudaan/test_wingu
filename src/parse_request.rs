use axum::{
    body::{Body, to_bytes},
    extract::Request,
};

use crate::error::ErrorString;

/// Parse queue message from body
pub async fn parse(req: Request<Body>) -> Result<String, ErrorString> {
    let body = req.into_body();

    // Unwrap body
    let bytes = match to_bytes(body, usize::MAX).await {
        Ok(value) => value,
        Err(err) => return Err(format!("Could not parse body to bytes: {}", err)),
    };

    if bytes.len() == 0 {
        return Err(format!("Bytes length is 0! {} ", bytes.len()));
    }

    // Parse to string
    let body = match String::from_utf8(bytes.to_vec()) {
        Ok(value) => value,
        Err(err) => return Err(format!("Could not parse bytes to string: {}", err)),
    };

    Ok(body)
}
