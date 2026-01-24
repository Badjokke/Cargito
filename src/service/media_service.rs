use crate::http::util;
use http_body_util::Full;
use hyper::{
    body::{Bytes, Incoming},
    service::Service,
    Request, Response, StatusCode,
};
use std::{future::Future, pin::Pin};

use crate::http::HttpErrorResult;
use crate::util::playlist_repository::PlaylistRepository;
struct MediaVariables(String, String, String);

impl MediaVariables {
    pub fn movie_name(&self) -> &String {
        return &self.0;
    }
    pub fn quality(&self) -> &String {
        return &self.1;
    }
    pub fn file_name(&self) -> &String {
        return &self.2;
    }
}
pub struct MediaService {}

impl Service<Request<Incoming>> for MediaService {
    type Response = Response<Full<Bytes>>;

    type Error = HttpErrorResult;

    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>>;

    fn call(&self, req: Request<Incoming>) -> Self::Future {
        Box::pin(async move {
            let path = req.uri().path().to_string();
            match Self::load_media_file(&path) {
                Ok(bytes) => Ok(util::create_success_response_for_media(bytes)),
                Err(err) => Err(err),
            }
        })
    }
}
impl MediaService {
    const PATH_PARAM_COUNT: usize = 4;
    pub fn new() -> Self {
        MediaService {}
    }
    fn load_media_file(path: &String) -> Result<Full<Bytes>, HttpErrorResult> {
        let media_variables_result =
            util::parse_path_variables(path, Self::PATH_PARAM_COUNT, |vars| {
                Self::path_variables_to_media_variables(vars)
            });
        if let Err(err) = media_variables_result {
            println!(
                "Unable to parse path_variables in media service, err: {:?}",
                err
            );
            return Err(HttpErrorResult::new(StatusCode::NOT_FOUND, None));
        }
        let media_variables = media_variables_result.unwrap();
        match PlaylistRepository::load_media_file(
            media_variables.movie_name(),
            media_variables.quality(),
            media_variables.file_name(),
        ) {
            Ok(content) => Ok(Full::new(Bytes::from(content))),
            Err(err) => {
                println!("Error occurred while loading media content: {:?}", err);
                Err(HttpErrorResult::new(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    None,
                ))
            }
        }
    }

    fn path_variables_to_media_variables(path_variables: Vec<String>) -> MediaVariables {
        let media_name = path_variables[1].clone();
        let media_quality = path_variables[2].clone();
        let media_file_name = path_variables[3].clone();
        MediaVariables(media_name, media_quality, media_file_name)
    }
}
