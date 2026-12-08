use crate::file_streamer::FileStreamer;
use crate::repl_streamer::ReplStreamer;

pub enum StreamType<'a> {
    ReplStream(ReplStreamer),
    FileStream(FileStreamer<'a>),
}

impl<'a> Stream for StreamType<'a> {
    fn get_tokens(&mut self) -> Vec<String> {
        match self {
            Self::FileStream(file_streamer) => file_streamer.get_tokens(),
            Self::ReplStream(repl_streamer) => repl_streamer.get_tokens(),
        }
    }
}

pub trait Stream {
    fn get_tokens(&mut self) -> Vec<String>;
}
