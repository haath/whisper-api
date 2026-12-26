/// The file format of subtitles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SubtitleFormat
{
    /// `SubRip`
    Srt,
    /// `WebVTT`
    Vtt,
}

impl SubtitleFormat
{
    pub(crate) const fn as_str(self) -> &'static str
    {
        match self
        {
            Self::Srt => "srt",
            Self::Vtt => "vtt",
        }
    }
}
