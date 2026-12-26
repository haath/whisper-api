#![allow(clippy::unwrap_used)]

use std::time::Duration;

use whisper_api::prelude::*;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_string_contains, method, path},
};

const INFERENCE_PATH: &str = "/v1/audio/transcriptions";

const TRANSCRIPTION: &str = r#"{
    "task": "transcribe",
    "language": "english",
    "duration": 11.0,
    "text": " Ask not\n what your country\n",
    "segments": [
        {
            "id": 0, "text": " Ask not", "start": 0.0, "end": 1.5, "tokens": [1, 2],
            "words": [
                {"word": " Ask", "start": 0.25, "end": 0.5, "t_dtw": -1, "probability": 0.75},
                {"word": " not", "start": -0.01, "end": -0.01, "t_dtw": -1, "probability": 0.5}
            ],
            "temperature": 0.0, "avg_logprob": -0.5, "no_speech_prob": 0.25
        },
        {
            "id": 1, "text": " what your country", "start": 1.5, "end": 3.0,
            "temperature": 0.0, "avg_logprob": null, "no_speech_prob": 0.25
        }
    ]
}"#;

fn audio() -> Audio
{
    Audio::from_bytes("test.wav", b"audio".as_slice())
}

fn request() -> TranscriptionRequest
{
    TranscriptionRequest::new(audio())
}

async fn server_with(request_method: &str, url_path: &str, response: ResponseTemplate)
-> MockServer
{
    let server = MockServer::start().await;

    Mock::given(method(request_method))
        .and(path(url_path))
        .respond_with(response)
        .mount(&server)
        .await;

    server
}

async fn sent_body(server: &MockServer) -> String
{
    let requests = server.received_requests().await.unwrap();

    String::from_utf8(requests[0].body.clone()).unwrap()
}

fn has_field(body: &str, name: &str, value: &str) -> bool
{
    body.contains(&format!("name=\"{name}\"\r\n\r\n{value}\r\n"))
}

#[tokio::test]
async fn parses_transcription()
{
    let response = ResponseTemplate::new(200).set_body_string(TRANSCRIPTION);
    let server = server_with("POST", INFERENCE_PATH, response).await;
    let client = WhisperClient::new(&server.uri()).unwrap();

    let transcription = client.transcribe(request()).await.unwrap();

    assert_eq!(transcription.text, "Ask not what your country");
    assert_eq!(transcription.language, "english");
    assert_eq!(transcription.duration, Duration::from_secs(11));
    assert_eq!(transcription.segments.len(), 2);

    let [first, second] = transcription.segments.as_slice()
    else
    {
        panic!("expected two segments");
    };
    assert_eq!(first.end, Duration::from_millis(1500));
    assert_eq!(first.words[0].start, Some(Duration::from_millis(250)));
    assert_eq!(first.words[1].start, None);
    assert_eq!(second.words, [] as [Word; 0]);
    assert_eq!(second.avg_logprob, None);
}

#[tokio::test]
async fn sends_only_the_options_that_are_set()
{
    let response = ResponseTemplate::new(200).set_body_string(TRANSCRIPTION);
    let server = server_with("POST", INFERENCE_PATH, response).await;
    let client = WhisperClient::new(&server.uri()).unwrap();

    client.transcribe(request()).await.unwrap();

    let body = sent_body(&server).await;
    assert!(body.contains("filename=\"test.wav\""));
    assert!(has_field(&body, "response_format", "verbose_json"));
    assert!(has_field(&body, "token_timestamps", "false"));
    assert!(!body.contains("name=\"language\""));
    assert!(!body.contains("name=\"max_len\""));
}

#[tokio::test]
async fn sends_all_options()
{
    let response = ResponseTemplate::new(200).set_body_string(TRANSCRIPTION);
    let server = server_with("POST", INFERENCE_PATH, response).await;
    let client = WhisperClient::new(&server.uri()).unwrap();

    let request = request()
        .language(Language::German)
        .translate(true)
        .prompt("Kennedy")
        .temperature(0.5)
        .beam_size(5)
        .max_segment_length(20);
    client.transcribe(request).await.unwrap();

    let body = sent_body(&server).await;
    assert!(has_field(&body, "language", "de"));
    assert!(has_field(&body, "translate", "true"));
    assert!(has_field(&body, "prompt", "Kennedy"));
    assert!(has_field(&body, "temperature", "0.5"));
    assert!(has_field(&body, "beam_size", "5"));
    assert!(has_field(&body, "max_len", "20"));
    assert!(has_field(&body, "token_timestamps", "true"));
}

#[tokio::test]
async fn returns_subtitles_unchanged()
{
    let subtitles = "WEBVTT\n\n00:00:00.000 --> 00:00:01.000\n Ask not\n\n";
    let server = MockServer::start().await;
    Mock::given(body_string_contains("\r\n\r\nvtt\r\n"))
        .respond_with(ResponseTemplate::new(200).set_body_string(subtitles))
        .mount(&server)
        .await;
    let client = WhisperClient::new(&server.uri()).unwrap();

    let result = client
        .transcribe_subtitles(request(), SubtitleFormat::Vtt)
        .await
        .unwrap();

    assert_eq!(result, subtitles);
}

#[tokio::test]
async fn detects_language()
{
    let response =
        ResponseTemplate::new(200).set_body_string(r#"{"text": "", "language": "greek"}"#);
    let server = server_with("POST", INFERENCE_PATH, response).await;
    let client = WhisperClient::new(&server.uri()).unwrap();

    assert_eq!(client.detect_language(audio()).await.unwrap(), "greek");
    assert!(has_field(
        &sent_body(&server).await,
        "detect_language",
        "true"
    ));
}

#[tokio::test]
async fn reports_json_and_plain_text_errors()
{
    let bodies = [
        (
            r#"{"error": "FFmpeg conversion failed."}"#,
            "FFmpeg conversion failed.",
        ),
        (
            "500 Internal Server Error\nstof",
            "500 Internal Server Error\nstof",
        ),
    ];

    for (body, expected) in bodies
    {
        let response = ResponseTemplate::new(500).set_body_string(body);
        let server = server_with("POST", INFERENCE_PATH, response).await;
        let client = WhisperClient::new(&server.uri()).unwrap();

        let error = client.transcribe(request()).await.unwrap_err();

        assert!(
            matches!(&error, Error::Server { status: 500, message } if message == expected),
            "{error:?}"
        );
    }
}

#[tokio::test]
async fn reports_invalid_response()
{
    let response = ResponseTemplate::new(200).set_body_string("not json");
    let server = server_with("POST", INFERENCE_PATH, response).await;
    let client = WhisperClient::new(&server.uri()).unwrap();

    let error = client.transcribe(request()).await.unwrap_err();

    assert!(matches!(error, Error::Decode(_)), "{error:?}");
}

#[tokio::test]
async fn reads_health()
{
    for (status, expected) in [(200, Health::Ready), (503, Health::LoadingModel)]
    {
        let server = server_with("GET", "/health", ResponseTemplate::new(status)).await;
        let client = WhisperClient::new(&server.uri()).unwrap();

        assert_eq!(client.health().await.unwrap(), expected);
    }
}

#[tokio::test]
async fn supports_path_prefix_and_custom_inference_path()
{
    let response = ResponseTemplate::new(200).set_body_string(TRANSCRIPTION);
    let server = server_with("POST", "/whisper/inference", response).await;
    let client = WhisperClient::new(&format!("{}/whisper/", server.uri()))
        .unwrap()
        .with_inference_path("/inference");

    client.transcribe(request()).await.unwrap();
}

#[test]
fn rejects_invalid_urls()
{
    for url in ["", "localhost:8081", "ftp://localhost"]
    {
        let error = WhisperClient::new(url).unwrap_err();

        assert!(matches!(error, Error::InvalidUrl { .. }), "{error:?}");
    }
}
