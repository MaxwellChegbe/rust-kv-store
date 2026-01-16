use key_value::KVStore;

pub fn main() -> std::io::Result<()> {
    let mut store = KVStore::open("data.db")?;

    store.set("name".to_string(), "Maxwell".to_string())?;
    store.set("country".to_string(), "Nigeria".to_string())?;
    store.set("date_of_birth".to_string(), "2003-09-30".to_string())?;
    store.set("language".to_string(), "Rust".to_string())?;
    store.set("project".to_string(), "Mini Storage Engine".to_string())?;

    println!("--- Before deletion ---");
    // Collect keys into a Vec first so we aren't holding a reference to 'store'
    let keys = store.keys(); 
    for key in keys {
        let value = store.get(&key)?.unwrap_or_else(|| "N/A".to_string());
        println!("{}: {}", key, value);
    }

    store.delete("language".to_string())?;

    println!("\n--- After deletion of 'language' ---");
    let keys = store.keys();
    for key in keys {
        let value = store.get(&key)?.unwrap_or_else(|| "N/A".to_string());
        println!("{}: {}", key, value);
    }

    store.compact()?;

    println!("\n--- After compaction ---");
    let keys = store.keys();
    for key in keys {
        // Note: passing &key here matches the expected &str
        let value = store.get(&key)?.unwrap_or_else(|| "N/A".to_string());
        println!("{}: {}", key, value);
    }

    Ok(())
}