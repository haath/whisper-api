use std::path::Path;

use reqwest::multipart::Part;

use crate::prelude::*;

/// An audio file to be sent to the server.
///
/// WAV is always supported. Support for other formats depends on the server, and is widest when it
/// runs with `--convert`.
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

    pub(crate) fn into_part(self) -> Part
    {
        Part::bytes(self.bytes).file_name(self.file_name)
    }
}
