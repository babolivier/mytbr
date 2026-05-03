use std::io;

use actix_web::{ResponseError, http::StatusCode};
use googlebooks_rs::errors::AppError;

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("serde error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("error from reqwest: {0}")]
    Reqwest(#[from] reqwest::Error),

    #[error("error from google books: {0}")]
    Google(#[from] AppError),

    #[error("I/O error: {0}")]
    Io(#[from] io::Error),

    #[error("Configuration parse error: {0}")]
    Toml(#[from] toml::de::Error),
}

impl ResponseError for Error {
    fn status_code(&self) -> StatusCode {
        match self {
            Error::Reqwest(error) => reqwest_error_to_status(error),
            Error::Google(app_error) => match app_error {
                AppError::Http { source } => reqwest_error_to_status(source),
                AppError::RateLimitExceeded { .. } => StatusCode::TOO_MANY_REQUESTS,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            },
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    fn error_response(&self) -> actix_web::HttpResponse<actix_web::body::BoxBody> {
        log::error!("Generating error for request: {self}");
        let res = actix_web::HttpResponse::new(self.status_code());
        res.set_body(actix_web::body::BoxBody::new(vec![]))
    }
}

fn reqwest_error_to_status(error: &reqwest::Error) -> StatusCode {
    if error.is_status() {
        // There's a couple of unwraps here which *should* be fine,
        // because we know that:
        //  * The error come from a status error (so
        //    `error.status()` doesn't return `None`)
        //  * `StatusCode` is `http::StatusCode` on both sides.
        error.status().unwrap().as_u16().try_into().unwrap()
    } else {
        StatusCode::INTERNAL_SERVER_ERROR
    }
}
