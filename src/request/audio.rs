use std::path::Path;

use reqwest::multipart::Part;

#[cfg(feature = "convert")]
use crate::convert::{encode_wav, to_samples};
use crate::prelude::*;

/// An audio file to be sent to the server.
///
/// WAV is always supported. Support for other formats depends on the server, and is widest when it
/// runs with `--convert`.
///
/// With the `convert` feature, `into_wav` converts other formats before they're sent.
#[derive(Debug, Clone)]
pub struct Audio
{
    file_name: String,
    bytes: Vec<u8>,
}

impl Audio
{
    /// Reads an audio file.
    ///
    /// # Errors
    ///
    /// If the file can't be read.
    pub async fn from_path(path: impl AsRef<Path>) -> Result<Self>
    {
        let path = path.as_ref();
        let bytes = tokio::fs::read(path).await?;
        let file_name = path.file_name().unwrap_or_default().to_string_lossy();

        Ok(Self::from_bytes(file_name, bytes))
    }

    /// Uses the contents of an audio file that is already in memory.
    ///
    /// The file name is only used in the server's logs.
    pub fn from_bytes(file_name: impl Into<String>, bytes: impl Into<Vec<u8>>) -> Self
    {
        Self {
            file_name: file_name.into(),
            bytes: bytes.into(),
        }
    }

    /// Converts the audio to 16 kHz mono WAV, which every server supports.
    ///
    /// This is useful when the server runs without `--convert`. The result can be larger than the
    /// original, so over a slow connection it can be faster to leave the conversion to the server.
    ///
    /// # Errors
    ///
    /// If the audio can't be decoded, because its format isn't supported or the file is corrupt.
    #[cfg(feature = "convert")]
    pub async fn into_wav(self) -> Result<Self>
    {
        run_blocking(move || {
            let wav = encode_wav(&self.to_samples()?)?;
            let path = Path::new(&self.file_name).with_extension("wav");

            Ok(Self::from_bytes(path.to_string_lossy(), wav))
        })
        .await
    }

    /// Decodes the audio to 16 kHz mono samples.
    #[cfg(feature = "convert")]
    pub(crate) async fn into_samples(self) -> Result<Vec<i16>>
    {
        run_blocking(move || self.to_samples()).await
    }

    /// Creates a WAV file from 16 kHz mono samples.
    #[cfg(feature = "convert")]
    pub(crate) fn from_samples(samples: &[i16]) -> Result<Self>
    {
        Ok(Self::from_bytes("audio.wav", encode_wav(samples)?))
    }

    pub(crate) fn into_part(self) -> Part
    {
        Part::bytes(self.bytes).file_name(self.file_name)
    }

    #[cfg(feature = "convert")]
    fn to_samples(&self) -> Result<Vec<i16>>
    {
        let extension = Path::new(&self.file_name)
            .extension()
            .and_then(|extension| extension.to_str());

        to_samples(&self.bytes, extension)
    }
}

/// Decoding and resampling are CPU-bound, and would block the async runtime.
#[cfg(feature = "convert")]
async fn run_blocking<T: Send + 'static>(
    convert: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T>
{
    tokio::task::spawn_blocking(convert)
        .await
        .map_err(|err| Error::Conversion(err.to_string()))?
}
