# Rust Mini Key-Value Storage Engine

A high-performance, Bitcask-inspired Key-Value storage engine written in Rust. This engine uses a log-structured hash table approach, providing fast writes and efficient lookups.

## Features

- **Append-Only Logging**: All writes (sets and deletes) are appended to the end of the file, ensuring high write throughput.
- **In-Memory Index**: Uses a `HashMap` to store key-to-offset mappings for $O(1)$ lookups.
- **Data Compaction**: A background-ready compaction process that removes stale data and merges records to save disk space.
- **Tombstone Deletion**: Handles record deletion using the "tombstone" pattern.
- **Crash Recovery**: Automatically rebuilds the in-memory index from the data file upon startup.

## How It Works



1. **Set**: Writes the key length, value length, key, and value to the end of `data.db` and updates the index with the byte offset.
2. **Get**: Looks up the byte offset in the `HashMap` and performs a single disk `seek` and `read`.
3. **Delete**: Appends a "tombstone" record (a record with a value length of 0) and removes the key from the index.
4. **Compact**: Scans the file and creates a new, smaller data file containing only the most recent version of each key.

   
   
