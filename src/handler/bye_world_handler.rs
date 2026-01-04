use hyper::StatusCode;

use crate::http::HttpErrorResult;

use super::RequestHandler;
pub struct ByeWorldHandler {}

impl RequestHandler for ByeWorldHandler {
    fn handle(req: hyper::Request<hyper::body::Incoming>) -> super::HandlerFuture {
        Box::pin(async { Err(HttpErrorResult::new(StatusCode::NOT_FOUND, None)) })
    }
}
