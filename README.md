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

## Converting audio

With the `convert` feature, audio can be converted to 16 kHz mono WAV before sending it. This way
the server doesn't need `--convert` or `ffmpeg`:

```toml
whisper-api = { version = "0.2", features = ["convert"] }
```

```rust,ignore
let audio = Audio::from_path("speech.m4a").await?.into_wav().await?;
```

- It decodes AAC, ADPCM, ALAC, FLAC, MP1, MP2, MP3, PCM and Vorbis, in the containers AIFF, CAF,
  MKV (including `.webm`), MP4, OGG and WAV. Opus isn't supported.
- An hour of audio becomes a WAV of about 115 MB. Over a slow connection, it can be faster to send
  the original and let the server convert it.
- The whole file is decoded in memory, which can take close to 1 GB per hour of audio.

## Streaming

The `convert` feature also adds `transcribe_stream`, which returns the segments of long audio as they
become available:

```rust,ignore
let mut stream = client.transcribe_stream(request).await?;

while let Some(segment) = stream.next_segment().await?
{
    println!("{:?}: {}", segment.start, segment.text);
}
```

- The server can't stream, so the audio is sent in windows of 30 seconds. Segments arrive in groups,
  one window at a time.
- The last segment of a window may be cut off, so it's transcribed again in the next one.
- Each window gets the request's prompt and the last few words before it as context. If that makes
  the model stop producing timestamps, the window is transcribed again without context.
- The whole file is still decoded in memory first, so this isn't suited for live recordings.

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
