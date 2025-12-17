use crc32fast::Hasher;
use std::time::{SystemTime, UNIX_EPOCH};
use crate::constant::{MAGIC, VERSION};

#[derive(Clone)]
#[repr(u8)]
pub enum RecordType {
    Append = 0,
    Delete = 1,
}


pub struct Record {
    pub record_type: RecordType,
    pub key: Vec<u8>,
    pub value: Vec<u8>,
}

impl Record {
    pub fn encode(&self) -> Vec<u8> {
        let key_len = self.key.len();
        let val_len = self.value.len();

        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;

        let mut buf = Vec::with_capacity(32 + key_len + val_len);

        buf.extend_from_slice(&MAGIC.to_le_bytes());
        buf.push(VERSION);
        buf.push(self.record_type.clone() as u8);
        buf.extend_from_slice(&0u16.to_le_bytes());
        buf.extend_from_slice(&key_len.to_le_bytes());
        buf.extend_from_slice(&val_len.to_le_bytes());


        let crc_pos = buf.len();
        buf.extend_from_slice(&0u32.to_le_bytes());
        buf.extend_from_slice(&timestamp.to_le_bytes());

        buf.extend_from_slice(&self.key);
        buf.extend_from_slice(&self.value);

        let mut hasher = Hasher::new();
        hasher.update(&buf[4..]);
        let crc = hasher.finalize();

        buf[crc_pos..crc_pos + 4].copy_from_slice(&crc.to_le_bytes());

        buf
    }
}