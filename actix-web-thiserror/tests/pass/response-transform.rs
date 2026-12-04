use actix_web::ResponseError as _;
use actix_web_thiserror::{ResponseError, ResponseTransform};
use thiserror::Error;

#[derive(Debug, Error, ResponseError)]
#[response(transform = custom)]
enum OuterError {
  #[error("custom transform")]
  Custom,
}

impl ResponseTransform for OuterError {
  fn transform(
    &self,
    _name: &str,
    _err: &dyn std::error::Error,
    _status_code: actix_web::http::StatusCode,
    _reason: Option<serde_json::Value>,
    _type: Option<String>,
    _details: Option<serde_json::Value>,
  ) -> actix_web::HttpResponse {
    actix_web::HttpResponse::ImATeapot().finish()
  }
}

#[derive(Debug, Error, ResponseError)]
enum GlobalError {
  #[error("global transform")]
  Global,
}

fn main() {
  assert_eq!(
    OuterError::Custom.error_response().status(),
    actix_web::http::StatusCode::IM_A_TEAPOT
  );
  assert_eq!(
    GlobalError::Global.error_response().status(),
    actix_web::http::StatusCode::INTERNAL_SERVER_ERROR
  );
}
