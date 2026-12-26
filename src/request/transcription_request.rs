use reqwest::multipart::Form;

use crate::prelude::*;

/// Audio to transcribe, and how to do it.
///
/// Options that aren't set are left to the server's defaults.
#[derive(Debug, Clone)]
pub struct TranscriptionRequest
{
    audio: Audio,
    language: Option<Language>,
    translate: Option<bool>,
    prompt: Option<String>,
    temperature: Option<f32>,
    beam_size: Option<u32>,
    max_segment_length: Option<u32>,
    word_timestamps: bool,
}

impl TranscriptionRequest
{
    #[must_use]
    pub const fn new(audio: Audio) -> Self
    {
        Self {
            audio,
            language: None,
            translate: None,
            prompt: None,
            temperature: None,
            beam_size: None,
            max_segment_length: None,
            word_timestamps: false,
        }
    }

    /// Sets the language spoken in the audio.
    ///
    /// If this isn't set, the server assumes the language it was started with, which is English
    /// unless configured otherwise. Setting the wrong language can yield a translation.
    #[must_use]
    pub const fn language(mut self, language: Language) -> Self
    {
        self.language = Some(language);
        self
    }

    /// Translates the transcription to English. Not all models are capable of this.
    #[must_use]
    pub const fn translate(mut self, translate: bool) -> Self
    {
        self.translate = Some(translate);
        self
    }

    /// Sets text that guides the model's style and the spelling of names.
    #[must_use]
    pub fn prompt(mut self, prompt: impl Into<String>) -> Self
    {
        self.prompt = Some(prompt.into());
        self
    }

    /// Sets the sampling temperature, between 0 and 1.
    #[must_use]
    pub const fn temperature(mut self, temperature: f32) -> Self
    {
        self.temperature = Some(temperature);
        self
    }

    /// Sets the number of beams for beam search, which is used for values above 1.
    #[must_use]
    pub const fn beam_size(mut self, beam_size: u32) -> Self
    {
        self.beam_size = Some(beam_size);
        self
    }

    /// Sets the length in characters after which segments are split, on word boundaries.
    #[must_use]
    pub const fn max_segment_length(mut self, length: u32) -> Self
    {
        self.max_segment_length = Some(length);
        self
    }

    /// Includes the start and end of each word.
    ///
    /// This makes the server split segments after 60 characters, unless
    /// [`Self::max_segment_length`] is set.
    #[must_use]
    pub const fn word_timestamps(mut self, word_timestamps: bool) -> Self
    {
        self.word_timestamps = word_timestamps;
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

    fn into_form(self, response_format: &'static str) -> Form
    {
        // The server can only split segments when it has the timestamps of their tokens.
        let token_timestamps = self.word_timestamps || self.max_segment_length.is_some();

        let form = Form::new()
            .part("file", self.audio.into_part())
            .text("response_format", response_format)
            .text("no_timestamps", "false")
            .text("token_timestamps", token_timestamps.to_string())
            .text("split_on_word", token_timestamps.to_string());

        let options = [
            ("language", self.language.map(|l| l.code().to_owned())),
            ("translate", self.translate.map(|t| t.to_string())),
            ("prompt", self.prompt),
            ("temperature", self.temperature.map(|t| t.to_string())),
            ("beam_size", self.beam_size.map(|b| b.to_string())),
            ("max_len", self.max_segment_length.map(|l| l.to_string())),
        ];

        options
            .into_iter()
            .filter_map(|(name, value)| Some((name, value?)))
            .fold(form, |form, (name, value)| form.text(name, value))
    }
}
