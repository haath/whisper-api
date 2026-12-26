use reqwest::multipart::Form;

use super::RequestOptions;
use crate::prelude::*;

/// Audio to transcribe, and how to do it.
///
/// Options that aren't set are left to the server's defaults.
#[derive(Debug, Clone)]
pub struct TranscriptionRequest
{
    audio: Audio,
    options: RequestOptions,
}

impl TranscriptionRequest
{
    #[must_use]
    pub const fn new(audio: Audio) -> Self
    {
        Self {
            audio,
            options: RequestOptions::new(),
        }
    }

    /// Sets the language spoken in the audio.
    ///
    /// If this isn't set, the server assumes the language it was started with, which is English
    /// unless configured otherwise. Setting the wrong language can yield a translation.
    #[must_use]
    pub const fn language(mut self, language: Language) -> Self
    {
        self.options.language = Some(language);
        self
    }

    /// Translates the transcription to English. Not all models are capable of this.
    #[must_use]
    pub const fn translate(mut self, translate: bool) -> Self
    {
        self.options.translate = Some(translate);
        self
    }

    /// Sets text that guides the model's style and the spelling of names.
    #[must_use]
    pub fn prompt(mut self, prompt: impl Into<String>) -> Self
    {
        self.options.prompt = Some(prompt.into());
        self
    }

    /// Sets the sampling temperature, between 0 and 1.
    #[must_use]
    pub const fn temperature(mut self, temperature: f32) -> Self
    {
        self.options.temperature = Some(temperature);
        self
    }

    /// Sets the number of beams for beam search, which is used for values above 1.
    #[must_use]
    pub const fn beam_size(mut self, beam_size: u32) -> Self
    {
        self.options.beam_size = Some(beam_size);
        self
    }

    /// Sets the length in characters after which segments are split, on word boundaries.
    #[must_use]
    pub const fn max_segment_length(mut self, length: u32) -> Self
    {
        self.options.max_segment_length = Some(length);
        self
    }

    /// Includes the start and end of each word.
    ///
    /// This makes the server split segments after 60 characters, unless
    /// [`Self::max_segment_length`] is set.
    #[must_use]
    pub const fn word_timestamps(mut self, word_timestamps: bool) -> Self
    {
        self.options.word_timestamps = word_timestamps;
        self
    }

    pub(crate) fn into_transcription_form(self) -> Form
    {
        // Calculating the probability of each language is slow, and the results aren't used.
        self.into_form("verbose_json")
            .text("no_language_probabilities", "true")
    }

    pub(crate) fn into_subtitles_form(self, format: SubtitleFormat) -> Form
    {
        self.into_form(format.as_str())
    }

    pub(crate) fn into_detection_form(self) -> Form
    {
        self.into_form("json").text("detect_language", "true")
    }

    #[cfg(feature = "convert")]
    pub(crate) fn into_parts(self) -> (Audio, RequestOptions)
    {
        (self.audio, self.options)
    }

    #[cfg(feature = "convert")]
    pub(crate) const fn from_parts(audio: Audio, options: RequestOptions) -> Self
    {
        Self { audio, options }
    }

    fn into_form(self, response_format: &'static str) -> Form
    {
        let form = Form::new()
            .part("file", self.audio.into_part())
            .text("response_format", response_format)
            .text("no_timestamps", "false");

        self.options.add_to_form(form)
    }
}
