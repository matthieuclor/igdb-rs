use std::{fmt, time::Duration};

use serde::Deserialize;

#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    Network(Box<dyn std::error::Error + Send + Sync>),
    Timeout,
    Decode(serde_json::Error),
    RateLimited { retry_after: Option<Duration> },
    Auth { status: u16, message: String },
    Api { status: u16, message: String },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Network(error) => write!(f, "IGDB request failed: {error}"),
            Self::Timeout => write!(f, "IGDB request timed out"),
            Self::Decode(error) => write!(f, "IGDB response could not be decoded: {error}"),
            Self::RateLimited { .. } => write!(f, "IGDB rate limit reached"),
            Self::Auth { status, message } => {
                write!(f, "Twitch authentication returned {status}: {message}")
            }
            Self::Api { status, message } => write!(f, "IGDB returned {status}: {message}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Network(error) => Some(error.as_ref()),
            Self::Decode(error) => Some(error),
            _ => None,
        }
    }
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        if error.is_timeout() {
            Self::Timeout
        } else {
            Self::Network(Box::new(error.without_url()))
        }
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
pub(crate) enum ErrorBody {
    List(Vec<ErrorItem>),
    Object { message: Option<String> },
}

#[derive(Deserialize)]
pub(crate) struct ErrorItem {
    title: Option<String>,
    cause: Option<String>,
}

pub(crate) fn error_message(body: &[u8]) -> String {
    match serde_json::from_slice::<ErrorBody>(body) {
        Ok(ErrorBody::List(items)) => items
            .into_iter()
            .map(|item| match (item.title, item.cause) {
                (Some(title), Some(cause)) => format!("{title}: {cause}"),
                (title, cause) => title.or(cause).unwrap_or_default(),
            })
            .collect::<Vec<_>>()
            .join(", "),
        Ok(ErrorBody::Object { message }) => message.unwrap_or_default(),
        Err(_) => String::new(),
    }
}
