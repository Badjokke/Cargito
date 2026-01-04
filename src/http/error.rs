use crate::util::either::Either;
use http_body_util::{Empty, Full};
use hyper::{body::Bytes, StatusCode};
use std::fmt::Display;

#[derive(Debug)]
pub struct HttpErrorResult {
    pub status_code: StatusCode,
    error_message: Option<String>,
}

impl std::error::Error for HttpErrorResult {}
impl Display for HttpErrorResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{{\"status_code\":{{ {} }}, \"message\": {{ {} }}",
            self.status_code,
            self.get_error_message_or_empty_string()
        )
    }
}
impl HttpErrorResult {
    pub fn new(status_code: StatusCode, error_message: Option<String>) -> Self {
        return HttpErrorResult {
            status_code,
            error_message,
        };
    }

    fn get_error_message_or_empty_string(&self) -> String {
        if let Some(message) = &self.error_message {
            return message.clone();
        }
        return String::new();
    }

    pub fn message_to_body(&self) -> Either<Full<Bytes>, Empty<String>> {
        if let Some(message) = &self.error_message {
            return Either::Left(Full::new(Bytes::from(message.clone())));
        }
        Either::Right(Empty::new())
    }
}
