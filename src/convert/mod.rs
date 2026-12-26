//! Conversion of audio files to the format that whisper works with.

mod decode;
mod pcm;
mod resample;
mod wav;

use decode::decode;
use pcm::to_pcm;
use resample::resample;
pub use wav::encode_wav;

use crate::prelude::*;

/// The sample rate that whisper models work with.
pub const WHISPER_SAMPLE_RATE: u32 = 16_000;

/// Samples of a single channel.
struct MonoAudio
{
    samples: Vec<f32>,
    sample_rate: u32,
}

/// Converts an audio file to 16 kHz mono samples.
pub fn to_samples(bytes: &[u8], extension: Option<&str>) -> Result<Vec<i16>>
{
    let audio = decode(bytes, extension).map_err(|err| Error::Conversion(err.to_string()))?;
    let audio = resample(audio, WHISPER_SAMPLE_RATE)?;

    Ok(to_pcm(&audio))
}
