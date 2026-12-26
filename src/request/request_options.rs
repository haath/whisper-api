use reqwest::multipart::Form;

use crate::prelude::*;

/// Everything in a request except the audio.
#[derive(Debug, Clone)]
pub struct RequestOptions
{
    pub language: Option<Language>,
    /// The name of a language that was detected earlier, which replaces `language`.
    pub detected_language: Option<String>,
    pub translate: Option<bool>,
    pub prompt: Option<String>,
    pub temperature: Option<f32>,
    pub beam_size: Option<u32>,
    pub max_segment_length: Option<u32>,
    pub word_timestamps: bool,
}

impl RequestOptions
{
    pub const fn new() -> Self
    {
        Self {
            language: None,
            detected_language: None,
            translate: None,
            prompt: None,
            temperature: None,
            beam_size: None,
            max_segment_length: None,
            word_timestamps: false,
        }
    }

    pub fn add_to_form(self, form: Form) -> Form
    {
        // The server can only split segments when it has the timestamps of their tokens.
        let token_timestamps = self.word_timestamps || self.max_segment_length.is_some();
        let language = self
            .detected_language
            .or_else(|| self.language.map(|l| l.code().to_owned()));

        let options = [
            ("token_timestamps", Some(token_timestamps.to_string())),
            ("split_on_word", Some(token_timestamps.to_string())),
            ("language", language),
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
