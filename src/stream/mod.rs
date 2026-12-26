//! Transcription of long audio in windows, so that segments are available early.

mod context;
mod split;
mod transcription_stream;
mod window;

use context::Context;
use split::split;
pub use transcription_stream::*;
use window::Window;
