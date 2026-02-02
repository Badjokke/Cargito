use std::future::Future;
use std::pin::Pin;

use crate::trie::SegmentTrie;
use crate::{http::HttpErrorResult, service::CorsService};
use http_body_util::Full;
use hyper::{
    body::{Bytes, Incoming},
    service::Service,
    Method, Request, Response,
};
type HandlerResult = Response<Full<Bytes>>;
type HandlerError = HttpErrorResult;
pub type HandlerFuture = Pin<Box<dyn Future<Output = Result<HandlerResult, HandlerError>> + Send>>;
type Handler = Pin<
    Box<
        dyn Service<
                Request<Incoming>,
                Response = HandlerResult,
                Error = HandlerError,
                Future = HandlerFuture,
            > + Send
            + Sync,
    >,
>;

pub struct Router {
    handlers: SegmentTrie<Handler>,
    request_interceptors: Vec<Box<dyn Fn(&mut Request<Incoming>) + Send + Sync>>,
    fallback_handler: Option<Handler>,
}

impl Router {
    pub fn with_fallback_handler(fallback_handler: Handler) -> Self {
        let mut router = Router {
            handlers: SegmentTrie::new(),
            request_interceptors: vec![],
            fallback_handler: Some(fallback_handler),
        };
        router.register_cors_handler();
        router
    }

    fn register_cors_handler(&mut self) {
        println!("Registering cors handler");
        self.handlers.insert(
            format!("{} {}", Method::OPTIONS.as_str(), "/").as_str(),
            Box::pin(CorsService::new()),
        );
    }

    pub fn get(self: &mut Self, path: &str, handler: Handler) {
        println!("Registered GET for path: {path}");
        self.handlers.insert(
            format!("{} {}", Method::GET.as_str(), path).as_str(),
            handler,
        );
    }

    pub fn handle_request(self: &Self, mut request: Request<Incoming>) -> HandlerFuture {
        self.apply_request_interceptors(&mut request);
        let path = format!("{} {}", request.method().as_str(), request.uri().path());
        println!("Handling request for path: {path}");
        if let Some(handler) = self.handlers.retrieve_value(path.as_str()) {
            return handler.call(request);
        }
        if let Some(fallback_handler) = &self.fallback_handler {
            return fallback_handler.call(request);
        }
        panic!("No handler for {path}");
    }

    fn apply_request_interceptors(self: &Self, request: &mut Request<Incoming>) {
        println!("Invoking request interceptors");
        self.request_interceptors
            .iter()
            .for_each(|interceptor| interceptor(request));
    }
}
