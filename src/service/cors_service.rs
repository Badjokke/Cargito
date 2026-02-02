use std::{future::Future, pin::Pin};

use http_body_util::Full;
use hyper::{
    body::{Bytes, Incoming},
    service::Service,
    Request, Response, StatusCode,
};

use crate::http::{util::empty_full, HttpErrorResult};

pub struct CorsService {}

impl Service<Request<Incoming>> for CorsService {
    type Response = Response<Full<Bytes>>;

    type Error = HttpErrorResult;

    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn call(&self, req: Request<Incoming>) -> Self::Future {
        Box::pin(async {
            Ok(Response::builder()
                .status(StatusCode::OK)
                .header("Access-Control-Allow-Origin", "*")
                .header("Access-Control-Allow-Headers", "*")
                .header("Access-Control-Allow-Methods", "POST, GET, OPTIONS")
                .body(empty_full())
                .unwrap())
        })
    }
}
impl CorsService {
    pub fn new() -> Self {
        CorsService {}
    }
}
