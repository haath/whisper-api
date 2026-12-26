use reqwest::{Client, Url, multipart::Form};

use super::response::{DetectedLanguage, read_health, read_json, read_text};
use crate::prelude::*;

const DEFAULT_INFERENCE_PATH: &str = "/v1/audio/transcriptions";
const HEALTH_PATH: &str = "/health";

/// Client for a whisper.cpp server.
///
/// The server processes one request at a time, so concurrent requests wait for each other. For
/// that reason there is no timeout by default. One can be set through [`Self::with_http_client`].
#[derive(Debug, Clone)]
pub struct WhisperClient
{
    http: Client,
    base_url: Url,
    inference_path: String,
}

impl WhisperClient
{
    /// Creates a client for the server at the given address, such as `http://localhost:8081`.
    ///
    /// # Errors
    ///
    /// If the address is not a valid HTTP URL, or the HTTP client can't be initialized.
    pub fn new(base_url: &str) -> Result<Self>
    {
        Ok(Self {
            http: Client::builder().build()?,
            base_url: parse_base_url(base_url)?,
            inference_path: DEFAULT_INFERENCE_PATH.to_owned(),
        })
    }

    /// Replaces the HTTP client, to configure things like timeouts and proxies.
    #[must_use]
    pub fn with_http_client(mut self, http: Client) -> Self
    {
        self.http = http;
        self
    }

    /// Sets the path that the server was given with `--inference-path`.
    ///
    /// The default is `/v1/audio/transcriptions`. A server started without that option uses
    /// `/inference`.
    #[must_use]
    pub fn with_inference_path(mut self, path: impl Into<String>) -> Self
    {
        self.inference_path = path.into();
        self
    }

    /// Checks whether the server is ready to transcribe.
    ///
    /// # Errors
    ///
    /// If the server can't be reached, or responds with an unexpected status.
    pub async fn health(&self) -> Result<Health>
    {
        let response = self.http.get(self.endpoint(HEALTH_PATH)).send().await?;

        read_health(response).await
    }

    /// Transcribes audio into text with timestamps.
    ///
    /// # Errors
    ///
    /// If the request fails, or the server can't process the audio.
    pub async fn transcribe(&self, request: TranscriptionRequest) -> Result<Transcription>
    {
        let response = self.infer(request.into_transcription_form()).await?;

        read_json(response).await
    }

    /// Transcribes long audio in windows of 30 seconds, to get the first segments early.
    ///
    /// The whole audio is decoded before this returns, but no request is sent until the first call
    /// to [`TranscriptionStream::next_segment`].
    ///
    /// Unlike with [`Self::transcribe`], word timestamps don't cause segments to be split.
    ///
    /// # Errors
    ///
    /// If the audio can't be decoded, because its format isn't supported or the file is corrupt.
    #[cfg(feature = "convert")]
    pub async fn transcribe_stream(
        &self,
        request: TranscriptionRequest,
    ) -> Result<TranscriptionStream>
    {
        TranscriptionStream::new(self.clone(), request).await
    }

    /// Transcribes audio into the contents of a subtitle file.
    ///
    /// # Errors
    ///
    /// If the request fails, or the server can't process the audio.
    pub async fn transcribe_subtitles(
        &self,
        request: TranscriptionRequest,
        format: SubtitleFormat,
    ) -> Result<String>
    {
        let response = self.infer(request.into_subtitles_form(format)).await?;

        read_text(response).await
    }

    /// Detects the spoken language without transcribing, and returns its name, such as `english`.
    ///
    /// # Errors
    ///
    /// If the request fails, or the server can't process the audio.
    pub async fn detect_language(&self, audio: Audio) -> Result<String>
    {
        let request = TranscriptionRequest::new(audio);
        let response = self.infer(request.into_detection_form()).await?;
        let detected: DetectedLanguage = read_json(response).await?;

        Ok(detected.language)
    }

    async fn infer(&self, form: Form) -> Result<reqwest::Response>
    {
        let url = self.endpoint(&self.inference_path);

        Ok(self.http.post(url).multipart(form).send().await?)
    }

    /// Appends to the path of the base URL, which is not empty if the server has a path prefix.
    fn endpoint(&self, path: &str) -> Url
    {
        let prefix = self.base_url.path().trim_end_matches('/');
        let path = path.trim_start_matches('/');

        let mut url = self.base_url.clone();
        url.set_path(&format!("{prefix}/{path}"));
        url
    }
}

fn parse_base_url(base_url: &str) -> Result<Url>
{
    let invalid_url = |reason: String| Error::InvalidUrl {
        url: base_url.to_owned(),
        reason,
    };

    let url = Url::parse(base_url).map_err(|err| invalid_url(err.to_string()))?;

    // An address without a scheme, like `localhost:8081`, is parsed as having the scheme `localhost`.
    if !matches!(url.scheme(), "http" | "https")
    {
        return Err(invalid_url(
            "must start with http:// or https://".to_owned(),
        ));
    }

    Ok(url)
}
