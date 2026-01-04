use http_body_util::Full;
use hyper::body::Bytes;

pub fn empty_full() -> Full<Bytes> {
    Full::new(Bytes::from(String::new()))
}
