//! Recording serialization and match replay projection.

pub mod codec;
pub mod record_io;
pub mod replay_journal;
pub mod replay_sampler;

pub use codec::{
    FileJournalRecorder, JsonRecordReader, JsonRecordWriter, RecordReader, RecordWriter,
};
pub use record_io::{
    json_journal_file_reader, json_journal_file_writer, json_journal_memory_reader,
    json_journal_memory_writer, write_json_record, SharedBytes,
};
pub use replay_journal::ReplayJournalRecorder;
pub use replay_sampler::{ReplaySampler, DEFAULT_SAMPLE_RATE_HZ};

#[cfg(test)]
#[path = "codec_tests.rs"]
mod codec_tests;

#[cfg(test)]
#[path = "replay_sampler_tests.rs"]
mod replay_sampler_tests;
