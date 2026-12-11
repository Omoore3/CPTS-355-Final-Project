use crate::file_streamer::FileStreamer;
use crate::repl_streamer::ReplStreamer;

/// Choose between a choice of streams for sourcing a token stream.
pub enum StreamType<'a> {
    ReplStream(ReplStreamer),
    FileStream(FileStreamer<'a>),
}

impl<'a> Stream for StreamType<'a> {
    /// Get a token stream from a type of stream.
    fn get_tokens(&mut self) -> Vec<String> {
        match self {
            Self::FileStream(file_streamer) => file_streamer.get_tokens(),
            Self::ReplStream(repl_streamer) => repl_streamer.get_tokens(),
        }
    }
}

/// Contractually ensure that a token stream can be obtained from a simple call.
pub trait Stream {
    fn get_tokens(&mut self) -> Vec<String>;
}

#[cfg(test)]
mod scheme_streamer_tests {
    // use super::*;
}
