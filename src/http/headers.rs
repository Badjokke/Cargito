use hyper::header::{HeaderName, HeaderValue};

pub const MEDIA_CONTENT_TYPE: HttpHeader =
    HttpHeader("content-type", "application/vnd.apple.mpegurl");
pub const PUBLIC_CACHE_HEADER: HttpHeader = HttpHeader("cache-control", "public");

pub struct HttpHeader(&'static str, &'static str);

impl TryInto<HeaderName> for HttpHeader {
    type Error = hyper::http::Error;

    fn try_into(self) -> Result<HeaderName, Self::Error> {
        Ok(HeaderName::from_static(self.0))
    }
}

impl TryInto<HeaderValue> for HttpHeader {
    type Error = hyper::http::Error;

    fn try_into(self) -> Result<HeaderValue, Self::Error> {
        Ok(HeaderValue::from_static(self.1))
    }
}
