use crate::router::{HandlerResult, Router};
use http_body_util::Full;
use hyper::{
    body::{Bytes, Incoming},
    service::Service,
    Request, Response,
};

pub struct RouterSevice {
    pub router: Router,
}

impl Service<Request<Incoming>> for RouterSevice {
    type Response = Response<Full<Bytes>>;
    type Error = hyper::Error;
    type Future = HandlerResult;

    fn call(&self, req: Request<Incoming>) -> Self::Future {
        let handler = self.router.handle_request(req);
        return handler;
    }
}
