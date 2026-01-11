use std::{future::Future, pin::Pin};

use http_body_util::Full;
use hyper::{
    body::{Bytes, Incoming},
    service::Service,
    Request, Response,
};

use crate::http::HttpErrorResult;

pub struct HelloWorldService {}

impl HelloWorldService {
    pub fn new() -> Self {
        HelloWorldService {}
    }
}

impl Service<Request<Incoming>> for HelloWorldService {
    type Response = Response<Full<Bytes>>;

    type Error = HttpErrorResult;

    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn call(&self, req: Request<Incoming>) -> Self::Future {
        Box::pin(async move {
            Ok(Response::new(Full::new(Bytes::from(format!(
                "Hello, {}!",
                req.uri().path()
            )))))
        })
    }
}
