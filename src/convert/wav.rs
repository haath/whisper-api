use std::io::Cursor;

use hound::{SampleFormat, WavSpec, WavWriter};

use super::WHISPER_SAMPLE_RATE;
use crate::prelude::*;

/// Encodes 16 kHz mono samples as WAV.
pub fn encode_wav(samples: &[i16]) -> Result<Vec<u8>>
{
    write_wav(samples).map_err(|err| Error::Conversion(err.to_string()))
}

fn write_wav(samples: &[i16]) -> hound::Result<Vec<u8>>
{
    let spec = WavSpec {
        channels: 1,
        sample_rate: WHISPER_SAMPLE_RATE,
        bits_per_sample: 16,
        sample_format: SampleFormat::Int,
    };

    let mut bytes = Vec::new();
    let mut writer = WavWriter::new(Cursor::new(&mut bytes), spec)?;

    for &sample in samples
    {
        writer.write_sample(sample)?;
    }

    writer.finalize()?;

    Ok(bytes)
}
