use crate::models::file_metadata::FileMetadata;
use anyhow::{Context, Ok, Result};
use serde_json;
use std::fs;
use std::path::Path;

pub struct IndexStore {
    path: String,
}

impl IndexStore {
    pub fn new<P: Into<String>>(path: P) -> Self {
        Self { path: path.into() }
    }

    pub fn load(&self) -> Result<Vec<FileMetadata>> {
        let path = Path::new(&self.path);
        if !path.exists() {
            return Ok(Vec::new());
        }

        let data = fs::read_to_string(path)
            .with_context(|| format!("Unable to read content {}", &self.path))?;
        let index =
            serde_json::from_str(&data).with_context(|| format!("Unable to parse json data"))?;
        Ok(index)
    }

    pub fn save(&self, index: &[FileMetadata]) -> Result<()> {
        let data = serde_json::to_string_pretty(index)?;
        fs::write(&self.path, data)
            .with_context(|| format!("Could not write to path {}", &self.path))?;

        Ok(())
    }
}
