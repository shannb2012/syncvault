mod index_store;
mod indexer;
mod models;

use anyhow::Result;
use index_store::IndexStore;
use indexer::FileIndexer;

fn main() -> Result<()> {
    let index_path = ".syncvault_index.json";
    let root_path = "./test_data";

    println!("🔍 Starting incremental scan...");

    let store = IndexStore::new(index_path);
    let previous_index = store.load()?;
    let indexer = FileIndexer::new(root_path, previous_index);

    let new_index = indexer.build_index()?;

    println!("✅ Indexed {} files.", new_index.len());
    store.save(&new_index)?;

    Ok(())
}
