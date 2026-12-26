use std::{collections::VecDeque, time::Duration};

use super::{
    Context, Window, split,
    window::{duration_of, is_segmented},
};
use crate::{prelude::*, request::RequestOptions};

/// More characters than a segment can have. Without a limit, the server uses 60.
const WHOLE_SEGMENT: u32 = 10_000;

/// A transcription in progress, created by [`WhisperClient::transcribe_stream`].
///
/// The audio is sent in windows of 30 seconds. The last segment of a window may be cut off, so it's
/// dropped, and the next window starts where it did. Each window is given the prompt of the request
/// and the last words before it as context.
#[derive(Debug)]
pub struct TranscriptionStream
{
    client: WhisperClient,
    options: RequestOptions,
    max_segment_length: Option<u32>,
    samples: Vec<i16>,
    /// The sample at which the next window starts.
    position: usize,
    context: Context,
    language: Option<String>,
    /// Segments that were received but not returned yet.
    segments: VecDeque<Segment>,
}

impl TranscriptionStream
{
    pub(crate) async fn new(client: WhisperClient, request: TranscriptionRequest) -> Result<Self>
    {
        let (audio, mut options) = request.into_parts();
        let context = Context::new(options.prompt.take());
        let max_segment_length = options.max_segment_length.take();

        if options.word_timestamps || max_segment_length.is_some()
        {
            options.max_segment_length = Some(WHOLE_SEGMENT);
        }

        Ok(Self {
            client,
            options,
            max_segment_length,
            samples: audio.into_samples().await?,
            position: 0,
            context,
            language: None,
            segments: VecDeque::new(),
        })
    }

    /// Returns the next segment, or `None` at the end of the audio.
    ///
    /// A request is only sent when all segments of the previous window have been returned. If one
    /// fails, or the future is dropped, calling this again repeats the request.
    ///
    /// # Errors
    ///
    /// If the request fails, or the server can't process the audio.
    pub async fn next_segment(&mut self) -> Result<Option<Segment>>
    {
        while self.segments.is_empty()
            && let Some(window) = Window::new(self.position, self.samples.len())
        {
            let transcription = self.transcribe(window).await?;

            self.accept(window, transcription);
        }

        Ok(self.segments.pop_front())
    }

    /// The name of the language, such as `english`. Available once there is a segment.
    #[must_use]
    pub fn language(&self) -> Option<&str>
    {
        self.language.as_deref()
    }

    /// The length of the whole audio.
    #[must_use]
    pub const fn duration(&self) -> Duration
    {
        duration_of(self.samples.len())
    }

    /// Transcribes a window with context, or without it if the context impairs the segmentation.
    async fn transcribe(&self, window: Window) -> Result<Transcription>
    {
        let prompt = window
            .uses_context()
            .then(|| self.context.to_prompt())
            .flatten();

        if prompt.is_some()
        {
            let transcription = self.request(window, prompt).await?;

            if is_segmented(&transcription.segments)
            {
                return Ok(transcription);
            }
        }

        self.request(window, None).await
    }

    async fn request(&self, window: Window, prompt: Option<String>) -> Result<Transcription>
    {
        let audio = Audio::from_samples(&self.samples[window.range()])?;
        let options = RequestOptions {
            prompt,
            detected_language: self.language.clone(),
            ..self.options.clone()
        };

        self.client
            .transcribe(TranscriptionRequest::from_parts(audio, options))
            .await
    }

    fn accept(&mut self, window: Window, transcription: Transcription)
    {
        let mut segments = transcription.segments;

        self.position = window.take_complete(&mut segments);
        window.shift(&mut segments);

        // The language that is detected in silence is arbitrary, and shouldn't be kept.
        if !segments.is_empty()
        {
            self.language = Some(transcription.language);
        }

        for segment in &segments
        {
            self.context.push(&segment.text);
        }

        match self.max_segment_length
        {
            Some(length) => self.segments.extend(
                segments
                    .into_iter()
                    .flat_map(|segment| split(segment, length as usize)),
            ),
            None => self.segments.extend(segments),
        }
    }
}
