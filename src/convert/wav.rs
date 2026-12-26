use std::io::Cursor;

use hound::{SampleFormat, WavSpec, WavWriter};
use symphonia::core::audio::conv::IntoSample;

use super::MonoAudio;
use crate::prelude::*;

/// Encodes audio as 16-bit WAV.
pub fn encode_wav(audio: &MonoAudio) -> Result<Vec<u8>>
{
    write_wav(audio).map_err(|err| Error::Conversion(err.to_string()))
}

fn write_wav(audio: &MonoAudio) -> hound::Result<Vec<u8>>
{
    let spec = WavSpec {
        channels: 1,
        sample_rate: audio.sample_rate,
        bits_per_sample: 16,
        sample_format: SampleFormat::Int,
    };

    let mut bytes = Vec::new();
    let mut writer = WavWriter::new(Cursor::new(&mut bytes), spec)?;

    for &sample in &audio.samples
    {
        let sample: i16 = sample.into_sample();
        writer.write_sample(sample)?;
    }

    writer.finalize()?;

    Ok(bytes)
}
