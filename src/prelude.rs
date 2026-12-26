pub(crate) use crate::error::Result;
#[cfg(feature = "convert")]
pub use crate::stream::TranscriptionStream;
pub use crate::{
    client::WhisperClient,
    error::Error,
    request::{Audio, Language, SubtitleFormat, TranscriptionRequest},
    response::{Health, Segment, Transcription, Word},
};
