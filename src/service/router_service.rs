use crate::handler::HandlerFuture;
use crate::http::util;
use crate::{http::HttpErrorResult, router::Router};
use http_body_util::Full;
use hyper::{
    body::{Bytes, Incoming},
    service::Service,
    Request, Response,
};
use std::{future::Future, pin::Pin};

type RouterServiceResult = Result<Response<Full<Bytes>>, hyper::Error>;
type RouterServiceFuture = Pin<Box<dyn Future<Output = RouterServiceResult> + Send>>;

pub struct RouterSevice {
    pub router: Router,
}

impl Service<Request<Incoming>> for RouterSevice {
    type Response = Response<Full<Bytes>>;
    type Error = hyper::Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn call(&self, req: Request<Incoming>) -> Self::Future {
        let handler_result = self.router.handle_request(req);
        Self::process_handler_result(handler_result)
    }
}

impl RouterSevice {
    fn process_handler_result(handler_result: HandlerFuture) -> RouterServiceFuture {
        Box::pin(async {
            match handler_result.await {
                Ok(result) => Self::build_hyper_success_response(result),
                Err(error) => Self::build_hyper_error_response(error),
            }
        })
    }

    fn build_hyper_success_response(
        handler_response: Response<Full<Bytes>>,
    ) -> RouterServiceResult {
        let (head, body) = handler_response.into_parts();
        Ok(Response::from_parts(head, body))
    }

    fn build_hyper_error_response(handler_error_response: HttpErrorResult) -> RouterServiceResult {
        let builder = Response::builder().status(handler_error_response.status_code);
        let message_as_body = handler_error_response.message_to_body();
        if let Some(full) = message_as_body.left {
            return Ok(builder.body(full).unwrap());
        }
        return Ok(builder.body(util::empty_full()).unwrap());
    }
}
