use crate::handler;
use crate::trie::SegmentTrie;
use hyper::{body::Incoming, Method, Request};

type Handler = fn(Request<Incoming>) -> handler::HandlerFuture;

pub struct Router {
    handlers: SegmentTrie<Handler>,
    request_interceptors: Vec<fn(&mut Request<Incoming>)>,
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
        self.handlers.insert(
            format!("{} {}", Method::GET.as_str(), path).as_str(),
            handler,
        );
    }

    pub fn handle_request(self: &Self, mut request: Request<Incoming>) -> handler::HandlerFuture {
        self.apply_request_interceptors(&mut request);
        let path = format!("{} {}", request.method().as_str(), request.uri().path());
        println!("Handling request for path: {path}");
        if let Some(handler) = self.handlers.retrieve_value(path.as_str()) {
            return handler(request);
        }
        if let Some(fallback_handler) = self.fallback_handler {
            return fallback_handler(request);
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
