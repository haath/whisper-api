//! Tests for the conversion of audio to WAV.

#![cfg(feature = "convert")]
#![allow(clippy::unwrap_used)]

use std::io::Cursor;

use hound::{SampleFormat, WavReader, WavSpec, WavWriter};
use whisper_api::prelude::*;
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures");

/// Converts the audio and sends it to a mock server, and returns the request's body.
async fn upload_converted(audio: Audio) -> Vec<u8>
{
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"language": "english"}"#))
        .mount(&server)
        .await;

    let client = WhisperClient::new(&server.uri()).unwrap();
    let audio = audio.into_wav().await.unwrap();
    client.detect_language(audio).await.unwrap();

    let requests = server.received_requests().await.unwrap();
    requests[0].body.clone()
}

fn find(body: &[u8], needle: &[u8]) -> Option<usize>
{
    body.windows(needle.len()).position(|bytes| bytes == needle)
}

/// Reads the samples of the uploaded WAV, after checking that it's in the expected format.
fn uploaded_samples(body: &[u8]) -> Vec<i16>
{
    let start = find(body, b"RIFF").unwrap();
    let reader = WavReader::new(&body[start..]).unwrap();

    assert_eq!(reader.spec(), wav_spec(1, 16_000));

    reader.into_samples().map(Result::unwrap).collect()
}

const fn wav_spec(channels: u16, sample_rate: u32) -> WavSpec
{
    WavSpec {
        channels,
        sample_rate,
        bits_per_sample: 16,
        sample_format: SampleFormat::Int,
    }
}

fn wav(spec: WavSpec, samples: impl IntoIterator<Item = i16>) -> Vec<u8>
{
    let mut bytes = Vec::new();
    let mut writer = WavWriter::new(Cursor::new(&mut bytes), spec).unwrap();
    samples
        .into_iter()
        .for_each(|sample| writer.write_sample(sample).unwrap());
    writer.finalize().unwrap();

    bytes
}

#[tokio::test]
async fn converts_compressed_audio()
{
    for file_name in ["jfk.mp3", "jfk.m4a"]
    {
        let audio = Audio::from_path(format!("{FIXTURES}/{file_name}"))
            .await
            .unwrap();

        let body = upload_converted(audio).await;

        let samples = uploaded_samples(&body);
        assert!(samples.len().abs_diff(11 * 16_000) < 1_600, "{file_name}");
        assert!(find(&body, b"filename=\"jfk.wav\"").is_some());
    }
}

#[tokio::test]
async fn mixes_channels_and_resamples()
{
    let frames = (0..44_100).flat_map(|_| [16_000, 0]);
    let audio = Audio::from_bytes("stereo.wav", wav(wav_spec(2, 44_100), frames));

    let samples = uploaded_samples(&upload_converted(audio).await);

    assert_eq!(samples.len(), 16_000);
    assert!(samples[8_000].abs_diff(8_000) < 100, "{}", samples[8_000]);
}

#[tokio::test]
async fn keeps_samples_that_are_already_in_the_right_format()
{
    let expected = [0, 1, -1, 12_345, i16::MAX, i16::MIN];
    let audio = Audio::from_bytes("mono.wav", wav(wav_spec(1, 16_000), expected));

    assert_eq!(uploaded_samples(&upload_converted(audio).await), expected);
}

#[tokio::test]
async fn rejects_undecodable_audio()
{
    let opus = Audio::from_path(format!("{FIXTURES}/jfk.opus"))
        .await
        .unwrap();
    let junk = Audio::from_bytes("junk.mp3", b"junk".as_slice());

    for audio in [opus, junk]
    {
        let error = audio.into_wav().await.unwrap_err();

        assert!(matches!(error, Error::Conversion(_)), "{error:?}");
    }
}
