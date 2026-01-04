use http_body_util::Full;
use hyper::{body::Bytes, Response};

use super::RequestHandler;

pub struct HelloWorldHandler {}

impl RequestHandler for HelloWorldHandler {
    fn handle(req: hyper::Request<hyper::body::Incoming>) -> super::HandlerFuture {
        Box::pin(async move {
            Ok(Response::new(Full::new(Bytes::from(format!(
                "Hello, {}!",
                req.uri().path()
            )))))
        })
    }
}
