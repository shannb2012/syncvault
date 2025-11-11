// src/indexer.rs
use crate::models::file_metadata::FileMetadata;
use anyhow::Result;
use chrono::{DateTime, Utc};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{self, Read};
use std::path::Path;
use walkdir::WalkDir;

pub struct FileIndexer {
    root_path: String,
    previous_index: Vec<FileMetadata>,
}

impl FileIndexer {
    pub fn new<P: Into<String>>(path: P, previous_index: Vec<FileMetadata>) -> Self {
        Self {
            root_path: path.into(),
            previous_index,
        }
    }

    /// Scans the given directory and builds a vector of FileMetadata entries
    pub fn build_index(&self) -> Result<Vec<FileMetadata>> {
        let mut files = Vec::new();

        for entry in WalkDir::new(&self.root_path)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            let path = entry.path();
            let metadata = fs::metadata(path)?;
            let last_modified: DateTime<Utc> = metadata.modified()?.into();
            let size = metadata.len();

            let rel_path = path
                .strip_prefix(&self.root_path)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            let cached = self.previous_index.iter().find(|f| f.path == rel_path);

            let hash = if let Some(prev) = cached {
                if prev.last_modified == last_modified && prev.size == size {
                    println!("⚡ Reusing cached hash for {}", rel_path);
                    prev.hash.clone()
                } else {
                    println!("🔄 File changed, Computing hash for {}", rel_path);
                    self.compute_hash(path)?
                }
            } else {
                println!("🆕 New file, Computing hash for {}", rel_path);
                self.compute_hash(path)?
            };

            files.push(FileMetadata {
                path: rel_path,
                last_modified,
                size,
                hash,
            });
        }

        Ok(files)
    }

    /// Computes a SHA-256 hash for a given file path
    fn compute_hash(&self, path: &Path) -> io::Result<String> {
        let mut file = fs::File::open(path)?;
        let mut hasher = Sha256::new();
        let mut buffer = [0u8; 8192];

        loop {
            let n = file.read(&mut buffer)?;
            if n == 0 {
                break;
            }
            hasher.update(&buffer[..n]);
        }

        Ok(format!("{:x}", hasher.finalize()))
    }
}
