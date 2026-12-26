use std::time::Duration;

use serde::{Deserialize, Deserializer, de::Error as _};

/// The text of an audio file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(from = "RawTranscription")]
#[non_exhaustive]
pub struct Transcription
{
    pub text: String,
    /// The name of the language, such as `english`.
    pub language: String,
    /// The length of the audio.
    pub duration: Duration,
    pub segments: Vec<Segment>,
}

/// A part of the transcription, usually a sentence or a phrase.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Segment
{
    /// The text as given by the model, which usually starts with a space.
    pub text: String,
    #[serde(deserialize_with = "seconds")]
    pub start: Duration,
    #[serde(deserialize_with = "seconds")]
    pub end: Duration,
    #[serde(default)]
    pub words: Vec<Word>,
    /// The average log probability of the segment's tokens.
    pub avg_logprob: Option<f32>,
    /// The probability that the segment doesn't contain speech.
    pub no_speech_prob: Option<f32>,
}

#[cfg(feature = "convert")]
impl Segment
{
    /// Moves the timestamps forward.
    pub(crate) fn shift(&mut self, offset: Duration)
    {
        self.start += offset;
        self.end += offset;

        for word in &mut self.words
        {
            word.start = word.start.map(|start| start + offset);
            word.end = word.end.map(|end| end + offset);
        }
    }
}

/// A token of the transcription, which is a word, a part of one, or punctuation.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Word
{
    /// The text as given by the model. A leading space means that a new word starts here.
    #[serde(rename = "word")]
    pub text: String,
    pub probability: f32,
    /// Only available if the request asks for word timestamps, or limits the segment length.
    #[serde(default, deserialize_with = "optional_seconds")]
    pub start: Option<Duration>,
    /// Only available if the request asks for word timestamps, or limits the segment length.
    #[serde(default, deserialize_with = "optional_seconds")]
    pub end: Option<Duration>,
}

#[derive(Deserialize)]
struct RawTranscription
{
    language: String,
    #[serde(deserialize_with = "seconds")]
    duration: Duration,
    segments: Vec<Segment>,
}

impl From<RawTranscription> for Transcription
{
    fn from(raw: RawTranscription) -> Self
    {
        Self {
            text: join_segments(&raw.segments),
            language: raw.language,
            duration: raw.duration,
            segments: raw.segments,
        }
    }
}

/// The text in the response has a line break after each segment, even in the middle of a sentence.
fn join_segments(segments: &[Segment]) -> String
{
    let text: String = segments.iter().map(|s| s.text.as_str()).collect();

    text.trim().to_owned()
}

fn seconds<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Duration, D::Error>
{
    let seconds = f64::deserialize(deserializer)?;

    Duration::try_from_secs_f64(seconds).map_err(D::Error::custom)
}

/// The server uses negative values for timestamps that it couldn't determine.
fn optional_seconds<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Duration>, D::Error>
{
    let seconds = Option::<f64>::deserialize(deserializer)?;

    Ok(seconds.and_then(|s| Duration::try_from_secs_f64(s).ok()))
}
