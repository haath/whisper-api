pub(crate) use crate::error::Result;
pub use crate::{
    client::WhisperClient,
    error::Error,
    request::{Audio, Language, SubtitleFormat, TranscriptionRequest},
    response::{Health, Segment, Transcription, Word},
};
