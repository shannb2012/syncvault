use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionInfo {
    pub version_id: String,
    pub parent_version: Option<String>,
    pub commit_message: Option<String>,
    pub timestamp: i64,
}
