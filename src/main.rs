mod segment_writer;
mod record;
mod constant;

use std::path::Path;
use record::{Record, RecordType};
use segment_writer::SegmentWriter;

fn main() -> std::io::Result<()> {
    let path = Path::new("/Users/rahulhegde/RustroverProjects/flashdb/data/segment-000001.log");
    let mut writer = SegmentWriter::open(path)?;

    // append values
    writer.append(&Record {
        record_type: RecordType::Append,
        key: b"user:1".to_vec(),
        value: b"login".to_vec(),
    })?;

    writer.append(&Record {
        record_type: RecordType::Append,
        key: b"user:1".to_vec(),
        value: b"logout".to_vec(),
    })?;

    // delete key
    writer.append(&Record {
        record_type: RecordType::Append,
        key: b"user:1".to_vec(),
        value: Vec::new(),
    })?;

    writer.sync()?; // durability point
    Ok(())
}
