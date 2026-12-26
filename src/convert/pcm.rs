use symphonia::core::audio::conv::IntoSample;

use super::MonoAudio;

pub fn to_pcm(audio: &MonoAudio) -> Vec<i16>
{
    audio
        .samples
        .iter()
        .map(|&sample| sample.into_sample())
        .collect()
}
