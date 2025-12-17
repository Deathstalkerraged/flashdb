use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

use crate::record::Record;

pub struct SegmentWriter {
    file: File,
    pub bytes_written: u64,
}

impl SegmentWriter {
    pub fn open(path: &Path) -> io::Result<Self> {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .write(true)
            .open(path)?;

        let bytes_written = file.metadata()?.len();

        Ok(Self {
            file,
            bytes_written,
        })
    }

    pub fn append(&mut self, record: &Record) -> io::Result<u64> {
        let encoded = record.encode();
        let offset = self.bytes_written;

        self.file.write_all(&encoded)?;
        self.bytes_written += encoded.len() as u64;

        Ok(offset)
    }

    pub fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }

    pub fn sync(&mut self) -> io::Result<()> {
        self.file.sync_data()
    }
}
