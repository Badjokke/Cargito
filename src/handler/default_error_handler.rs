use crate::{
    handler::{handler::HandlerFuture, RequestHandler},
    http::util,
};
use hyper::{body::Incoming, Request, Response, StatusCode};
//default handler which just returns generic 404
pub struct DefaultErrorHandler {}

impl DefaultErrorHandler {
    pub fn new() -> Self {
        DefaultErrorHandler {}
    }
}
impl RequestHandler for DefaultErrorHandler {
    fn handle(req: Request<Incoming>) -> HandlerFuture {
        let (path, method) = (req.uri().path(), req.method());
        println!(
            "DefaultErrorService invoked for req:  {} {}. Returning 404.",
            method.as_str(),
            path
        );
        Box::pin(async {
            Ok(Response::builder()
                .status(StatusCode::NOT_FOUND)
                .body(util::empty_full())
                .unwrap())
        })
    }
}
