use std::{future::Future, pin::Pin};

use http_body_util::Full;
use hyper::{
    body::{Bytes, Incoming},
    service::Service,
    Request, Response, StatusCode,
};

use crate::http::HttpErrorResult;

pub struct DefaultErrorService {}
impl Service<Request<Incoming>> for DefaultErrorService {
    type Response = Response<Full<Bytes>>;

    type Error = HttpErrorResult;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn call(&self, req: Request<Incoming>) -> Self::Future {
        let request_uri = req.uri().to_string();
        Box::pin(async move { Ok(Self::create_404_response(&request_uri)) })
    }
}
impl DefaultErrorService {
    pub fn new() -> Self {
        DefaultErrorService {}
    }
    fn create_404_response(uri: &String) -> Response<Full<Bytes>> {
        Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Full::new(Bytes::from(format!("No handler for {}", uri))))
            .expect("Failed to create a response struct")
    }
}
