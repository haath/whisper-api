use std::fmt::Display;

use rubato::{Fft, FixedSync, Resampler, audioadapter_buffers::direct::InterleavedSlice};

use super::MonoAudio;
use crate::prelude::*;

const CHUNK_SIZE: usize = 1024;
const CHANNELS: usize = 1;

pub fn resample(audio: MonoAudio, sample_rate: u32) -> Result<MonoAudio>
{
    if audio.sample_rate == sample_rate
    {
        return Ok(audio);
    }

    let frames = audio.samples.len();
    let input =
        InterleavedSlice::new(&audio.samples, CHANNELS, frames).map_err(conversion_error)?;

    let samples = create_resampler(audio.sample_rate, sample_rate)?
        .process_all(&input, frames, None)
        .map_err(conversion_error)?
        .take_data();

    Ok(MonoAudio {
        samples,
        sample_rate,
    })
}

fn create_resampler(from: u32, to: u32) -> Result<Fft<f32>>
{
    Fft::new(
        from as usize,
        to as usize,
        CHUNK_SIZE,
        CHANNELS,
        FixedSync::Both,
    )
    .map_err(conversion_error)
}

fn conversion_error(error: impl Display) -> Error
{
    Error::Conversion(error.to_string())
}
