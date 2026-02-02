use http_body_util::Full;
use hyper::{body::Bytes, Response, StatusCode};

use crate::http::{
    headers::{MEDIA_CONTENT_TYPE, PUBLIC_CACHE_HEADER},
    HttpErrorResult,
};

pub fn empty_full() -> Full<Bytes> {
    Full::new(Bytes::from(String::new()))
}

pub fn parse_path_variables<T>(
    path: &String,
    expected_param_count: usize,
    path_consumer: fn(Vec<String>) -> T,
) -> Result<T, HttpErrorResult> {
    let parts = path
        .split("/")
        .filter(|x| !x.is_empty())
        .map(|var| String::from(var))
        .collect::<Vec<String>>();
    println!("{parts:?}");
    if parts.len() != expected_param_count {
        return Err(HttpErrorResult::new(StatusCode::BAD_REQUEST, None));
    }
    Ok(path_consumer(parts))
}

pub fn create_success_response_for_media(body: Full<Bytes>) -> Response<Full<Bytes>> {
    Response::builder()
        .header(MEDIA_CONTENT_TYPE, MEDIA_CONTENT_TYPE)
        .header(PUBLIC_CACHE_HEADER, PUBLIC_CACHE_HEADER)
        .header("Access-Control-Allow-Origin", "*")
        .status(StatusCode::OK)
        .body(body)
        .expect("Failed to build response with builder")
}
