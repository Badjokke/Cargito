use std::{future::Future, pin::Pin};

use crate::trie::SegmentTrie;
use http_body_util::Full;
use hyper::{
    body::{Bytes, Incoming},
    Error, Request, Response,
};

pub type HandlerResult = Pin<Box<dyn Future<Output = Result<Response<Full<Bytes>>, Error>> + Send>>;
pub type Handler = fn(Request<Incoming>) -> HandlerResult;

pub struct Router {
    handlers: SegmentTrie<Handler>,
    request_interceptors: Vec<fn(&Request<Incoming>)>,
    fallback_handler: Option<Handler>,
}

impl Router {
    pub fn new() -> Self {
        return Router {
            handlers: SegmentTrie::new(),
            request_interceptors: vec![],
            fallback_handler: None,
        };
    }

    pub fn with_fallback_handler(fallback_handler: Handler) -> Self {
        return Router {
            handlers: SegmentTrie::new(),
            request_interceptors: vec![],
            fallback_handler: Some(fallback_handler),
        };
    }

    pub fn get(self: &mut Self, path: &str, handler: Handler) {
        println!("Registered GET for path: {path}");
        self.handlers.insert(format!("{}", path).as_str(), handler);
    }

    pub fn handle_request(self: &Self, request: Request<Incoming>) -> HandlerResult {
        let path = request.uri().path().as_ref();
        println!("Handling request for path: {path}");
        if let Some(handler) = self.handlers.retrieve_value(path) {
            return handler(request);
        }
        if let Some(fallback_handler) = self.fallback_handler {
            return fallback_handler(request);
        }
        panic!("No handler for {path}");
    }
}
