use http_body_util::Full;
use hyper::body::Bytes;
use hyper::server::conn::http1;
use hyper::{Error, Request, Response};
use hyper_util::rt::TokioIo;
use router::Router;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;

use crate::service::router_service::RouterSevice;
mod router;
mod service;
mod trie;
mod util;

async fn hello(req: Request<hyper::body::Incoming>) -> Result<Response<Full<Bytes>>, Error> {
    Ok(Response::new(Full::new(Bytes::from(format!(
        "Hello, {}!",
        req.uri().path()
    )))))
}

async fn create_tcp_listener() -> Result<TcpListener, std::io::Error> {
    let addr = SocketAddr::from(([127, 0, 0, 1], 8080));
    // We create a TcpListener and bind it to 127.0.0.1:3000
    TcpListener::bind(addr).await
}

fn add_routes(router: &mut Router) {
    router.get("/family/:user", |req| Box::pin(hello(req)));
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut router = Router::new();
    add_routes(&mut router);
    let router_service = Arc::new(RouterSevice { router: router });
    let listener = create_tcp_listener().await?;
    // We start a loop to continuously accept incoming connections
    loop {
        let (stream, _) = listener.accept().await?;

        // Use an adapter to access something implementing `tokio::io` traits as if they implement
        // `hyper::rt` IO traits.
        let io = TokioIo::new(stream);
        let router_sevice_clone = router_service.clone();
        // Spawn a tokio task to serve multiple connections concurrently
        tokio::task::spawn(async move {
            // Finally, we bind the incoming connection to our `hello` service
            if let Err(err) = http1::Builder::new()
                // `service_fn` converts our function in a `Service`
                .serve_connection(io, router_sevice_clone)
                .await
            {
                eprintln!("Error serving connection: {:?}", err);
            }
        });
    }
}
