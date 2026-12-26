//! Tests for the transcription of audio in windows.

#![cfg(feature = "convert")]
#![allow(clippy::unwrap_used)]

use std::{io::Cursor, time::Duration};

use hound::{SampleFormat, WavReader, WavSpec, WavWriter};
use whisper_api::prelude::*;
use wiremock::{Mock, MockServer, Request, ResponseTemplate, matchers::method};

const SAMPLE_RATE: u32 = 16_000;

/// The start, end and text of a segment, with times in seconds.
type TestSegment = (f32, f32, &'static str);

/// Audio in which each sample is the number of tenths of a second before it.
fn audio(seconds: u32) -> Audio
{
    let spec = WavSpec {
        channels: 1,
        sample_rate: SAMPLE_RATE,
        bits_per_sample: 16,
        sample_format: SampleFormat::Int,
    };
    let mut bytes = Vec::new();
    let mut writer = WavWriter::new(Cursor::new(&mut bytes), spec).unwrap();

    for index in 0..seconds * SAMPLE_RATE
    {
        let tenths = i16::try_from(index / (SAMPLE_RATE / 10)).unwrap();
        writer.write_sample(tenths).unwrap();
    }
    writer.finalize().unwrap();

    Audio::from_bytes("speech.wav", bytes)
}

fn response(segments: &[TestSegment]) -> ResponseTemplate
{
    let segments: Vec<String> = segments
        .iter()
        .map(|(start, end, text)| {
            format!(
                r#"{{"start": {start}, "end": {end}, "text": "{text}", "words": [
                    {{"word": "{text}", "start": {start}, "end": -0.01, "probability": 1}}
                ]}}"#
            )
        })
        .collect();

    ResponseTemplate::new(200).set_body_string(format!(
        r#"{{"language": "greek", "duration": 30, "segments": [{}]}}"#,
        segments.join(",")
    ))
}

/// Answers each request with the next response. Further requests fail.
async fn server_with(responses: Vec<ResponseTemplate>) -> MockServer
{
    let server = MockServer::start().await;

    for response in responses
    {
        Mock::given(method("POST"))
            .respond_with(response)
            .up_to_n_times(1)
            .mount(&server)
            .await;
    }

    server
}

async fn stream(server: &MockServer, request: TranscriptionRequest) -> TranscriptionStream
{
    WhisperClient::new(&server.uri())
        .unwrap()
        .transcribe_stream(request)
        .await
        .unwrap()
}

async fn collect(stream: &mut TranscriptionStream) -> Vec<(f32, f32, String)>
{
    let mut segments = Vec::new();

    while let Some(segment) = stream.next_segment().await.unwrap()
    {
        assert_eq!(segment.words[0].start, Some(segment.start));
        assert_eq!(segment.words[0].end, None);

        segments.push((
            segment.start.as_secs_f32(),
            segment.end.as_secs_f32(),
            segment.text,
        ));
    }

    segments
}

/// The first and last tenth of a second of the audio in each request.
async fn sent_windows(server: &MockServer) -> Vec<(i16, i16)>
{
    let requests = server.received_requests().await.unwrap();

    requests.iter().map(sent_window).collect()
}

fn sent_window(request: &Request) -> (i16, i16)
{
    let start = request
        .body
        .windows(4)
        .position(|bytes| bytes == b"RIFF")
        .unwrap();
    let samples: Vec<i16> = WavReader::new(&request.body[start..])
        .unwrap()
        .into_samples()
        .map(Result::unwrap)
        .collect();

    (samples[0], *samples.last().unwrap())
}

async fn sent_fields(server: &MockServer, name: &str) -> Vec<Option<String>>
{
    let requests = server.received_requests().await.unwrap();
    let header = format!("name=\"{name}\"\r\n\r\n");

    requests
        .iter()
        .map(|request| {
            let body = String::from_utf8_lossy(&request.body);
            let (_, rest) = body.split_once(&header)?;

            Some(rest.split_once("\r\n")?.0.to_owned())
        })
        .collect()
}

fn owned(segments: &[TestSegment]) -> Vec<(f32, f32, String)>
{
    segments
        .iter()
        .map(|&(start, end, text)| (start, end, text.to_owned()))
        .collect()
}

#[tokio::test]
async fn continues_from_the_segment_that_is_cut_off()
{
    let server = server_with(vec![
        response(&[
            (0.0, 12.0, " One"),
            (12.0, 25.5, " two"),
            (25.5, 30.0, " thr"),
        ]),
        response(&[(0.0, 4.5, " three"), (4.5, 14.5, " four")]),
    ])
    .await;
    let request = TranscriptionRequest::new(audio(40))
        .language(Language::Auto)
        .prompt("Numbers.");

    let mut stream = stream(&server, request).await;
    let segments = collect(&mut stream).await;

    assert_eq!(
        segments,
        owned(&[
            (0.0, 12.0, " One"),
            (12.0, 25.5, " two"),
            (25.5, 30.0, " three"),
            (30.0, 40.0, " four"),
        ])
    );
    assert_eq!(stream.language(), Some("greek"));
    assert_eq!(stream.duration(), Duration::from_secs(40));

    assert_eq!(sent_windows(&server).await, [(0, 299), (255, 399)]);
    assert_eq!(
        sent_fields(&server, "prompt").await,
        [
            Some("Numbers.".to_owned()),
            Some("Numbers. One two".to_owned())
        ]
    );
    assert_eq!(
        sent_fields(&server, "language").await,
        [Some("auto".to_owned()), Some("greek".to_owned())]
    );
}

#[tokio::test]
async fn keeps_a_segment_that_fills_the_window()
{
    let server = server_with(vec![
        response(&[(0.5, 30.0, " One")]),
        response(&[(0.0, 10.0, " two")]),
    ])
    .await;

    let mut stream = stream(&server, TranscriptionRequest::new(audio(40))).await;

    assert_eq!(
        collect(&mut stream).await,
        owned(&[(0.5, 30.0, " One"), (30.0, 40.0, " two")])
    );
}

#[tokio::test]
async fn skips_silence()
{
    let server = server_with(vec![response(&[]), response(&[(1.0, 2.0, " One")])]).await;
    let request = TranscriptionRequest::new(audio(40)).language(Language::Auto);

    let mut stream = stream(&server, request).await;

    assert_eq!(collect(&mut stream).await, owned(&[(31.0, 32.0, " One")]));
    assert_eq!(
        sent_fields(&server, "language").await,
        vec![Some("auto".to_owned()); 2]
    );
}

#[tokio::test]
async fn sends_no_context_with_a_short_remainder()
{
    let server = server_with(vec![
        response(&[(0.0, 28.0, " One"), (28.0, 30.0, " tw")]),
        response(&[(0.0, 4.0, " two")]),
    ])
    .await;

    let mut stream = stream(&server, TranscriptionRequest::new(audio(32))).await;
    collect(&mut stream).await;

    assert_eq!(sent_fields(&server, "prompt").await, [None, None]);
    assert_eq!(sent_windows(&server).await, [(0, 299), (280, 319)]);
}

#[tokio::test]
async fn repeats_a_window_without_context_if_it_has_no_timestamps()
{
    let server = server_with(vec![
        response(&[
            (0.0, 10.0, " One"),
            (10.0, 20.0, " two"),
            (20.0, 30.0, " thr"),
        ]),
        response(&[(0.0, 30.0, " three four fi")]),
        response(&[
            (0.0, 10.0, " three"),
            (10.0, 20.0, " four"),
            (20.0, 30.0, " fi"),
        ]),
        response(&[(0.0, 10.0, " five")]),
    ])
    .await;

    let mut stream = stream(&server, TranscriptionRequest::new(audio(55))).await;

    assert_eq!(
        collect(&mut stream).await,
        owned(&[
            (0.0, 10.0, " One"),
            (10.0, 20.0, " two"),
            (20.0, 30.0, " three"),
            (30.0, 40.0, " four"),
            (40.0, 50.0, " five"),
        ])
    );
    assert_eq!(
        sent_windows(&server).await,
        [(0, 299), (200, 499), (200, 499), (400, 549)]
    );
    assert_eq!(
        sent_fields(&server, "prompt").await,
        [
            None,
            Some(" One two".to_owned()),
            None,
            Some(" One two three four".to_owned())
        ]
    );
}

#[tokio::test]
async fn splits_segments_after_dropping_the_last()
{
    let words = r#"{"language": "english", "duration": 30, "segments": [
        {"start": 1, "end": 9, "text": " One two, three", "words": [
            {"word": " One", "start": 1, "end": 2, "probability": 1},
            {"word": " two", "start": 3, "end": 4, "probability": 1},
            {"word": ",", "start": 4, "end": 4, "probability": 1},
            {"word": " three", "start": 6, "end": 8, "probability": 1}
        ]},
        {"start": 9, "end": 30, "text": " four five", "words": [
            {"word": " four", "start": 9, "end": 10, "probability": 1},
            {"word": " five", "start": 25, "end": 30, "probability": 1}
        ]}
    ]}"#;
    let server = server_with(vec![
        ResponseTemplate::new(200).set_body_string(words),
        response(&[]),
    ])
    .await;
    let request = TranscriptionRequest::new(audio(35)).max_segment_length(9);

    let mut stream = stream(&server, request).await;
    let mut segments = Vec::new();
    while let Some(segment) = stream.next_segment().await.unwrap()
    {
        segments.push((segment.start.as_secs(), segment.end.as_secs(), segment.text));
    }

    assert_eq!(
        segments,
        [(1, 6, " One two,".to_owned()), (6, 9, " three".to_owned())]
    );
    assert_eq!(sent_windows(&server).await, [(0, 299), (90, 349)]);
    assert_eq!(
        sent_fields(&server, "max_len").await,
        vec![Some("10000".to_owned()); 2]
    );
}

#[tokio::test]
async fn repeats_a_failed_request()
{
    let server = server_with(vec![
        response(&[(0.0, 20.0, " One"), (20.0, 30.0, " tw")]),
        ResponseTemplate::new(500),
        response(&[(0.0, 14.0, " two")]),
    ])
    .await;
    let mut stream = stream(&server, TranscriptionRequest::new(audio(40))).await;

    assert_eq!(stream.next_segment().await.unwrap().unwrap().text, " One");
    let error = stream.next_segment().await.unwrap_err();
    assert!(
        matches!(error, Error::Server { status: 500, .. }),
        "{error:?}"
    );

    assert_eq!(collect(&mut stream).await, owned(&[(20.0, 34.0, " two")]));
    assert_eq!(
        sent_windows(&server).await,
        [(0, 299), (200, 399), (200, 399)]
    );
}

#[tokio::test]
async fn ends_without_a_request_if_there_is_no_audio_to_transcribe()
{
    let server = server_with(vec![]).await;
    let mut wav = Vec::new();
    let spec = WavSpec {
        channels: 1,
        sample_rate: SAMPLE_RATE,
        bits_per_sample: 16,
        sample_format: SampleFormat::Int,
    };
    let mut writer = WavWriter::new(Cursor::new(&mut wav), spec).unwrap();
    writer.write_sample(0).unwrap();
    writer.finalize().unwrap();
    let request = TranscriptionRequest::new(Audio::from_bytes("short.wav", wav));

    let mut stream = stream(&server, request).await;

    assert_eq!(collect(&mut stream).await, []);
    assert_eq!(sent_windows(&server).await, []);
}
