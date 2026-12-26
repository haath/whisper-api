use thiserror::Error as ThisError;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, ThisError)]
#[non_exhaustive]
pub enum Error
{
    /// The server's address isn't a valid HTTP URL.
    #[error("invalid server url \"{url}\": {reason}")]
    InvalidUrl
    {
        url: String, reason: String
    },

    /// Reading the audio file failed.
    #[error(transparent)]
    Io(#[from] std::io::Error),

    /// Converting the audio to WAV failed.
    #[cfg(feature = "convert")]
    #[error("failed to convert the audio: {0}")]
    Conversion(String),

    /// The request failed before a complete response was received.
    #[error(transparent)]
    Http(#[from] reqwest::Error),

    /// The server's response isn't in the expected format.
    #[error("unexpected response from the server: {0}")]
    Decode(#[from] serde_json::Error),

    /// The server answered with a status other than success.
    #[error("server responded with status {status}: {message}")]
    Server
    {
        status: u16, message: String
    },
}
