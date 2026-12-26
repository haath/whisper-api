use std::{ops::Range, time::Duration};

use crate::{convert::WHISPER_SAMPLE_RATE, prelude::*};

/// The length of audio that whisper models process at once.
const WINDOW_LENGTH: usize = samples_in(Duration::from_secs(30));

/// The server ignores audio that is shorter than this.
const MIN_LENGTH: usize = samples_in(Duration::from_millis(100));

/// The least audio to move forward by, so that a long segment can't stall the transcription.
const MIN_ADVANCE: Duration = Duration::from_secs(1);

/// Segments made by the model are shorter than this, unless it stopped producing timestamps.
const MAX_SEGMENT_LENGTH: Duration = Duration::from_secs(15);

/// With less audio than this, context tends to make the model repeat itself.
const MIN_LENGTH_FOR_CONTEXT: usize = samples_in(Duration::from_secs(5));

/// The part of the audio that is transcribed by one request.
#[derive(Debug, Clone, Copy)]
pub struct Window
{
    start: usize,
    end: usize,
    is_last: bool,
}

impl Window
{
    /// The window that starts at the given sample, unless there's no audio left.
    pub fn new(start: usize, total: usize) -> Option<Self>
    {
        let remaining = total.saturating_sub(start);

        (remaining >= MIN_LENGTH).then(|| Self {
            start,
            end: start + remaining.min(WINDOW_LENGTH),
            is_last: remaining <= WINDOW_LENGTH,
        })
    }

    pub const fn range(self) -> Range<usize>
    {
        self.start..self.end
    }

    pub const fn uses_context(self) -> bool
    {
        self.start == 0 || self.end - self.start > MIN_LENGTH_FOR_CONTEXT
    }

    /// Removes the segment that may be cut off by the end of the window, and returns the sample
    /// at which the next window starts.
    pub fn take_complete(self, segments: &mut Vec<Segment>) -> usize
    {
        if self.is_last
        {
            return self.end;
        }

        segments
            .pop_if(|segment| segment.start >= MIN_ADVANCE)
            .map_or(self.end, |cut_off| {
                self.end.min(self.start + samples_in(cut_off.start))
            })
    }

    /// Makes the timestamps relative to the start of the audio, instead of the window.
    pub fn shift(self, segments: &mut [Segment])
    {
        let offset = duration_of(self.start);

        for segment in segments
        {
            segment.shift(offset);
        }
    }
}

/// Whether the model divided the text into segments of a reasonable length.
pub fn is_segmented(segments: &[Segment]) -> bool
{
    segments
        .iter()
        .all(|segment| segment.end.saturating_sub(segment.start) < MAX_SEGMENT_LENGTH)
}

/// The length of a number of samples.
pub const fn duration_of(samples: usize) -> Duration
{
    const NANOS_PER_SAMPLE: u64 = 1_000_000_000 / WHISPER_SAMPLE_RATE as u64;

    Duration::from_nanos(samples as u64 * NANOS_PER_SAMPLE)
}

#[allow(clippy::cast_possible_truncation)]
const fn samples_in(duration: Duration) -> usize
{
    (duration.as_millis() * WHISPER_SAMPLE_RATE as u128 / 1_000) as usize
}
