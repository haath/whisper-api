use std::time::Duration;

use crate::prelude::*;

/// Splits a segment like the server does, before the words that would exceed the length.
///
/// The server isn't asked to do this, because it only knows roughly where each word starts. The
/// next window has to start at a boundary given by the model, or it could repeat or skip a word.
pub fn split(segment: Segment, max_length: usize) -> Vec<Segment>
{
    let mut parts: Vec<Segment> = Vec::new();
    let mut length = 0;

    for word in &segment.words
    {
        let word_length = word.text.chars().count();
        let is_too_long = length + word_length > max_length && word.text.starts_with(' ');

        match (parts.last_mut(), word.start)
        {
            (Some(part), Some(start)) if is_too_long =>
            {
                part.end = start;
                parts.push(part_of(&segment, start, word));
                length = word_length;
            }
            (Some(part), _) =>
            {
                part.text.push_str(&word.text);
                part.words.push(word.clone());
                length += word_length;
            }
            (None, _) =>
            {
                parts.push(part_of(&segment, segment.start, word));
                length = word_length;
            }
        }
    }

    match parts.last_mut()
    {
        Some(last) =>
        {
            last.end = segment.end;
            parts
        }
        None => vec![segment],
    }
}

fn part_of(segment: &Segment, start: Duration, word: &Word) -> Segment
{
    Segment {
        text: word.text.clone(),
        start,
        end: segment.end,
        words: vec![word.clone()],
        avg_logprob: segment.avg_logprob,
        no_speech_prob: segment.no_speech_prob,
    }
}
