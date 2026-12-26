//! Tests against a real server, at `WHISPER_API_URL` or `http://localhost:8081`.

#![allow(clippy::unwrap_used)]

use whisper_api::prelude::*;

const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/jfk.wav");

fn client() -> WhisperClient
{
    let url = std::env::var("WHISPER_API_URL");

    WhisperClient::new(url.as_deref().unwrap_or("http://localhost:8081")).unwrap()
}

async fn audio() -> Audio
{
    Audio::from_path(FIXTURE).await.unwrap()
}

#[tokio::test]
#[ignore = "requires a running server"]
async fn live_health()
{
    assert_eq!(client().health().await.unwrap(), Health::Ready);
}

#[tokio::test]
#[ignore = "requires a running server"]
async fn live_transcribe()
{
    let request = TranscriptionRequest::new(audio().await)
        .language(Language::Auto)
        .word_timestamps(true);

    let transcription = client().transcribe(request).await.unwrap();

    assert_eq!(transcription.language, "english");
    assert_eq!(transcription.duration.as_secs(), 11);
    assert!(
        transcription
            .text
            .contains("what your country can do for you")
    );
    assert!(transcription.segments[0].words[0].start.is_some());
}

#[tokio::test]
#[ignore = "requires a running server"]
async fn live_transcribe_subtitles()
{
    let request = TranscriptionRequest::new(audio().await).max_segment_length(20);

    let subtitles = client()
        .transcribe_subtitles(request, SubtitleFormat::Srt)
        .await
        .unwrap();

    assert!(subtitles.starts_with("1\n00:00:00,000 --> "));
    assert!(subtitles.matches(" --> ").count() > 1);
}

#[tokio::test]
#[ignore = "requires a running server"]
async fn live_detect_language()
{
    let language = client().detect_language(audio().await).await.unwrap();

    assert_eq!(language, "english");
}

#[tokio::test]
#[ignore = "requires a running server"]
async fn live_invalid_audio()
{
    let request = TranscriptionRequest::new(Audio::from_bytes("junk.wav", b"junk".as_slice()));

    let error = client().transcribe(request).await.unwrap_err();

    assert!(matches!(error, Error::Server { .. }), "{error:?}");
}

#[cfg(feature = "convert")]
#[tokio::test]
#[ignore = "requires a running server"]
async fn live_transcribe_converted()
{
    for extension in ["mp3", "m4a"]
    {
        let path = FIXTURE.replace(".wav", &format!(".{extension}"));
        let audio = Audio::from_path(path).await.unwrap();
        let request = TranscriptionRequest::new(audio.into_wav().await.unwrap());

        let transcription = client().transcribe(request).await.unwrap();

        assert!(
            transcription
                .text
                .contains("what your country can do for you"),
            "{extension}: {}",
            transcription.text
        );
    }
}

#[cfg(feature = "convert")]
#[tokio::test]
#[ignore = "requires a running server"]
async fn live_transcribe_stream()
{
    const REPETITIONS: usize = 4;

    let request = TranscriptionRequest::new(repeated_audio(REPETITIONS)).language(Language::Auto);
    let mut stream = client().transcribe_stream(request).await.unwrap();

    let mut segments = Vec::new();
    while let Some(segment) = stream.next_segment().await.unwrap()
    {
        segments.push(segment);
    }

    let text: String = segments.iter().map(|s| s.text.as_str()).collect();
    let phrase = "what your country can do for you";
    assert_eq!(text.matches(phrase).count(), REPETITIONS, "{text}");
    assert!(segments.is_sorted_by_key(|segment| segment.start));
    assert!(segments.last().unwrap().end <= stream.duration());
    assert_eq!(stream.language(), Some("english"));
}

/// The fixture, played several times in a row.
#[cfg(feature = "convert")]
fn repeated_audio(repetitions: usize) -> Audio
{
    let mut reader = hound::WavReader::open(FIXTURE).unwrap();
    let samples: Vec<i16> = reader.samples().map(Result::unwrap).collect();

    let mut bytes = Vec::new();
    let cursor = std::io::Cursor::new(&mut bytes);
    let mut writer = hound::WavWriter::new(cursor, reader.spec()).unwrap();
    for sample in samples.repeat(repetitions)
    {
        writer.write_sample(sample).unwrap();
    }
    writer.finalize().unwrap();

    Audio::from_bytes("repeated.wav", bytes)
}
