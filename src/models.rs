use serde::{Deserialize, Serialize};
use uuid::Uuid;
use std::time::SystemTime;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelMeta {
    pub id: Uuid,
    pub name: String,
    pub version: String,
    pub checksum: Option<String>,
    pub created_at: SystemTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Experiment {
    pub id: Uuid,
    pub name: String,
    pub params: serde_json::Value,
    pub metrics: serde_json::Value,
    pub created_at: SystemTime,
}
