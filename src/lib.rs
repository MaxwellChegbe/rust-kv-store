use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write, Seek, SeekFrom};

pub struct KVStore {
    file: File,
    path: String,
    index: HashMap<String, u64>, // key -> byte offset in the file
}

impl KVStore {
    /// Open (or create) the database file and rebuild the in-memory index
    pub fn open(path: &str) -> std::io::Result<Self> {
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(path)?;

        let mut index = HashMap::new();
        let mut offset = 0u64;

        loop {
            let mut len_buf = [0u8; 4];

            // Try to read key length
            if file.read_exact(&mut len_buf).is_err() {
                break; // EOF reached
            }
            let key_len = u32::from_le_bytes(len_buf) as usize;

            // Read value length
            if file.read_exact(&mut len_buf).is_err() { break; }
            let value_len = u32::from_le_bytes(len_buf) as usize;

            // Read key bytes
            let mut key_buf = vec![0u8; key_len];
            file.read_exact(&mut key_buf)?;
            let key = String::from_utf8(key_buf).unwrap();

            // Record where this key lives (the start of the record)
            if value_len == 0 {
                index.remove(&key);
            } else {
                index.insert(key, offset);
            }

            // Skip value bytes to move to the next record
            file.seek(SeekFrom::Current(value_len as i64))?;

            // Move the tracking offset forward
            offset += 4 + 4 + key_len as u64 + value_len as u64;
        }

        Ok(Self { 
            file, 
            path: path.to_string(), 
            index 
        })
    }

    /// Insert or update a key-value pair
    pub fn set(&mut self, key: String, value: String) -> std::io::Result<()> {
        let key_bytes = key.as_bytes();
        let value_bytes = value.as_bytes();

        let key_len = key_bytes.len() as u32;
        let value_len = value_bytes.len() as u32;

        // Append to the end of the file
        let offset = self.file.seek(SeekFrom::End(0))?;

        // Write record
        self.file.write_all(&key_len.to_le_bytes())?;
        self.file.write_all(&value_len.to_le_bytes())?;
        self.file.write_all(key_bytes)?;
        self.file.write_all(value_bytes)?;
        self.file.flush()?; // Ensure it's written to disk

        // Update index
        self.index.insert(key, offset);

        Ok(())
    }

    /// Retrieve the latest value for a key
    pub fn get(&mut self, key: &str) -> std::io::Result<Option<String>> {
        let &offset = match self.index.get(key) {
            Some(offset) => offset,
            None => return Ok(None),
        };

        // Jump directly to the record
        self.file.seek(SeekFrom::Start(offset))?;

        let mut len_buf = [0u8; 4];

        // Read key length
        self.file.read_exact(&mut len_buf)?;
        let key_len = u32::from_le_bytes(len_buf) as usize;

        // Read value length
        self.file.read_exact(&mut len_buf)?;
        let value_len = u32::from_le_bytes(len_buf) as usize;

        // Safety check for tombstones
        if value_len == 0 {
            return Ok(None);
        }

        // Skip key
        self.file.seek(SeekFrom::Current(key_len as i64))?;

        // Read value
        let mut value_buf = vec![0u8; value_len];
        self.file.read_exact(&mut value_buf)?;

        let value = String::from_utf8(value_buf).unwrap();
        Ok(Some(value))
    }

    pub fn delete(&mut self, key: String) -> std::io::Result<()> {
        let key_bytes = key.as_bytes();
        let key_len = key_bytes.len() as u32;
        let value_len = 0u32; // tombstone

        self.file.seek(SeekFrom::End(0))?;
        self.file.write_all(&key_len.to_le_bytes())?;
        self.file.write_all(&value_len.to_le_bytes())?;
        self.file.write_all(key_bytes)?;
        self.file.flush()?;

        // Remove from in-memory index
        self.index.remove(&key);

        Ok(())
    }

    pub fn compact(&mut self) -> std::io::Result<()> {
        let tmp_path = format!("{}.compact", self.path);
        let mut tmp_file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&tmp_path)?;

        // Open a separate handle to read from the current file
        let mut old_file = File::open(&self.path)?;
        let mut current_read_offset = 0u64;

        loop {
            let mut len_buf = [0u8; 4];
            if old_file.read_exact(&mut len_buf).is_err() { break; }
            let key_len = u32::from_le_bytes(len_buf) as usize;

            if old_file.read_exact(&mut len_buf).is_err() { break; }
            let value_len = u32::from_le_bytes(len_buf) as usize;

            let mut key_buf = vec![0u8; key_len];
            old_file.read_exact(&mut key_buf)?;
            let key = String::from_utf8(key_buf.clone()).unwrap();

            let mut value_buf = vec![0u8; value_len];
            old_file.read_exact(&mut value_buf)?;

            // Only transfer to new file if this is the CURRENT version of the key
            if let Some(&latest_offset) = self.index.get(&key) {
                if latest_offset == current_read_offset {
                    tmp_file.write_all(&(key_len as u32).to_le_bytes())?;
                    tmp_file.write_all(&(value_len as u32).to_le_bytes())?;
                    tmp_file.write_all(&key_buf)?;
                    tmp_file.write_all(&value_buf)?;
                }
            }

            current_read_offset += 4 + 4 + key_len as u64 + value_len as u64;
        }

        tmp_file.sync_all()?;
        fs::rename(&tmp_path, &self.path)?;

        // Re-open and refresh current state
        let refreshed = Self::open(&self.path)?;
        self.file = refreshed.file;
        self.index = refreshed.index;

        Ok(())
    }

    pub fn keys(&self) -> Vec<String> {
        self.index.keys().cloned().collect()
    }
}