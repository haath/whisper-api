use std::io::Cursor;

use symphonia::core::{
    audio::GenericAudioBufferRef,
    codecs::audio::{AudioDecoder, AudioDecoderOptions},
    errors::{Result, unsupported_error},
    formats::{FormatOptions, FormatReader, Track, TrackType, probe::Hint},
    io::{MediaSourceStream, MediaSourceStreamOptions},
    meta::MetadataOptions,
};

use super::MonoAudio;

/// Decodes the default audio track of a file, and mixes its channels into one.
pub fn decode(bytes: &[u8], extension: Option<&str>) -> Result<MonoAudio>
{
    let mut reader = open(bytes, extension)?;

    let Some(track) = reader.default_track(TrackType::Audio)
    else
    {
        return unsupported_error("no audio track");
    };
    let track_id = track.id;
    let mut decoder = create_decoder(track)?;

    decode_track(reader.as_mut(), track_id, decoder.as_mut())
}

fn open<'a>(bytes: &'a [u8], extension: Option<&str>) -> Result<Box<dyn FormatReader + 'a>>
{
    let stream = MediaSourceStream::new(
        Box::new(Cursor::new(bytes)),
        MediaSourceStreamOptions::default(),
    );

    let mut hint = Hint::new();
    if let Some(extension) = extension
    {
        hint.with_extension(extension);
    }

    symphonia::default::get_probe().probe(
        &hint,
        stream,
        FormatOptions::default(),
        MetadataOptions::default(),
    )
}

fn create_decoder(track: &Track) -> Result<Box<dyn AudioDecoder>>
{
    let Some(params) = track
        .codec_params
        .as_ref()
        .and_then(|params| params.audio())
    else
    {
        return unsupported_error("unknown audio codec");
    };

    symphonia::default::get_codecs().make_audio_decoder(params, &AudioDecoderOptions::default())
}

fn decode_track(
    reader: &mut dyn FormatReader,
    track_id: u32,
    decoder: &mut dyn AudioDecoder,
) -> Result<MonoAudio>
{
    let mut samples = Vec::new();
    let mut sample_rate = None;
    let mut interleaved = Vec::new();

    while let Some(packet) = reader.next_packet()?
    {
        if packet.track_id != track_id
        {
            continue;
        }

        let buffer = decoder.decode(&packet)?;
        let packet_rate = buffer.spec().rate();

        if *sample_rate.get_or_insert(packet_rate) != packet_rate
        {
            return unsupported_error("the sample rate changes");
        }

        append_mono(&buffer, &mut interleaved, &mut samples);
    }

    match sample_rate
    {
        Some(sample_rate) if !samples.is_empty() => Ok(MonoAudio {
            samples,
            sample_rate,
        }),
        _ => unsupported_error("no audio"),
    }
}

/// Appends the average of the channels. The `interleaved` buffer is reused between packets.
fn append_mono(
    buffer: &GenericAudioBufferRef<'_>,
    interleaved: &mut Vec<f32>,
    samples: &mut Vec<f32>,
)
{
    let channels = buffer.spec().channels().count().max(1);
    buffer.copy_to_vec_interleaved(interleaved);

    #[allow(clippy::cast_precision_loss)]
    let scale = 1.0 / channels as f32;

    samples.extend(
        interleaved
            .chunks_exact(channels)
            .map(|frame| frame.iter().sum::<f32>() * scale),
    );
}
