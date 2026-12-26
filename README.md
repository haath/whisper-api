# whisper-api

Client for transcribing audio with a [whisper.cpp](https://github.com/ggml-org/whisper.cpp) server.

```rust,no_run
use whisper_api::prelude::*;

async fn transcribe_file() -> Result<(), Error>
{
    let client = WhisperClient::new("http://localhost:8081")?;
    let audio = Audio::from_path("speech.mp3").await?;

    let request = TranscriptionRequest::new(audio)
        .language(Language::Auto)
        .word_timestamps(true);

    let transcription = client.transcribe(request).await?;

    println!("[{}] {}", transcription.language, transcription.text);

    for segment in &transcription.segments
    {
        println!("{:?} - {:?}: {}", segment.start, segment.end, segment.text);
    }

    Ok(())
}
```

The client can also:

- Create SRT and VTT subtitles, with `transcribe_subtitles`.
- Detect the spoken language, with `detect_language`.
- Check whether the server is ready, with `health`.

## Server

```sh
whisper-server -m models/ggml-large-v3-turbo.bin --port 8081 --convert \
    --inference-path /v1/audio/transcriptions
```

- `--convert` uses `ffmpeg` to accept more audio formats.
- `--inference-path` is optional. Without it, the server uses `/inference`, which has to be set on
  the client using `with_inference_path("/inference")`.

## Good to know

- **Language**: if a request doesn't set one, the server assumes the language it was started with,
  which is English by default. Use `Language::Auto` to detect it. The wrong language can yield a
  translation instead of a transcription.
- **Timeouts**: the server processes one request at a time, and the client has no timeout by default.
  Set one using `with_http_client`.
- **Words**: the entries in `Segment::words` are the model's tokens, so a long word can be split into
  several. A leading space marks the start of a new word.

## Tests

`cargo test` doesn't need a server. The tests that do use the one at `WHISPER_API_URL`, or
`http://localhost:8081` by default:

```sh
cargo test --test live -- --ignored
```

The recording in `tests/fixtures/jfk.wav` is from John F. Kennedy's inaugural address, and is in the
public domain.
