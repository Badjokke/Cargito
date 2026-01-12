use http_body_util::Full;
use hyper::{
    body::{Bytes, Incoming},
    service::Service,
    Request, Response, StatusCode,
};
use std::io::ErrorKind;
use std::{future::Future, pin::Pin};
use util::playlist_repository::PlaylistRepository;

use crate::{http::HttpErrorResult, util};

pub struct MasterPlaylistService {}

impl Service<Request<Incoming>> for MasterPlaylistService {
    type Response = Response<Full<Bytes>>;

    type Error = HttpErrorResult;

    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn call(&self, req: Request<Incoming>) -> Self::Future {
        let movie_name_result = Self::parse_movie_from_request_path(req.uri().path());
        if let Err(e) = movie_name_result {
            return Box::pin(async { Err(e) });
        }
        let movie_name = movie_name_result.unwrap();
        Box::pin(async move {
            match Self::load_master_playlist_file(&movie_name) {
                Ok(bytes) => Ok(Self::create_success_response(Full::new(bytes))),
                Err(e) => {
                    println!(
                        "Error loading master playlist file for movie {movie_name}, reason: {:?}",
                        e
                    );
                    Err(HttpErrorResult::new(StatusCode::NOT_FOUND, None))
                }
            }
        })
    }
}

impl MasterPlaylistService {
    const CONTENT_TYPE: (&str, &str) = ("Content-Type", "application/vnd.apple.mpegurl");
    const CONTENT_ENCODING: (&str, &str) = ("Content-Encoding", "gzip");
    const ROUTE_PARAM_COUNT: usize = 2;
    pub fn new() -> Self {
        MasterPlaylistService {}
    }
    fn load_master_playlist_file(movie_name: &String) -> Result<Bytes, ErrorKind> {
        match PlaylistRepository::load_master_playlist(movie_name) {
            Ok(content) => Ok(Bytes::from(content)),
            Err(err) => Err(err.kind()),
        }
    }

    fn parse_movie_from_request_path(path: &str) -> Result<String, HttpErrorResult> {
        let parts = path
            .split("/")
            .filter(|x| !x.is_empty())
            .collect::<Vec<&str>>();
        println!("{parts:?}");
        if parts.len() != Self::ROUTE_PARAM_COUNT {
            return Err(HttpErrorResult::new(StatusCode::BAD_REQUEST, None));
        }
        Ok(parts[1].to_string())
    }

    fn create_success_response(body: Full<Bytes>) -> Response<Full<Bytes>> {
        Response::builder()
            .header(Self::CONTENT_TYPE.0, Self::CONTENT_TYPE.1)
            .header(Self::CONTENT_ENCODING.0, Self::CONTENT_ENCODING.1)
            .status(StatusCode::OK)
            .body(body)
            .expect("Failed to build response with builder")
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_movie_from_request_path_test() {
        let path = "/movie/dale";
        let result = MasterPlaylistService::parse_movie_from_request_path(path);
        assert!(result.is_ok());
        assert_eq!("dale", result.unwrap());
    }
}
