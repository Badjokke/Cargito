use std::{future::Future, pin::Pin};

use http_body_util::Full;
use hyper::{
    body::{Bytes, Incoming},
    Request, Response,
};

use crate::http::HttpErrorResult;

type HandlerResult = Result<Response<Full<Bytes>>, HttpErrorResult>;
pub type HandlerFuture = Pin<Box<dyn Future<Output = HandlerResult> + Send>>;

pub trait RequestHandler {
    fn handle(req: Request<Incoming>) -> HandlerFuture;
}
