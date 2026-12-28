use crate::models::*;
use anyhow::Result;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;
use std::time::SystemTime;

#[derive(Clone, Default)]
pub struct InMemoryRegistry {
    models: Arc<RwLock<Vec<ModelMeta>>>,
    experiments: Arc<RwLock<Vec<Experiment>>>,
}

impl InMemoryRegistry {
    pub fn new() -> Self { Self::default() }

    pub async fn register_model(&self, name: &str, version: &str, checksum: Option<String>) -> Result<ModelMeta> {
        let meta = ModelMeta {
            id: Uuid::new_v4(),
            name: name.to_string(),
            version: version.to_string(),
            checksum,
            created_at: SystemTime::now(),
        };
        self.models.write().await.push(meta.clone());
        Ok(meta)
    }

    pub async fn list_models(&self) -> Result<Vec<ModelMeta>> {
        Ok(self.models.read().await.clone())
    }

    pub async fn log_experiment(&self, name: &str, params: serde_json::Value, metrics: serde_json::Value) -> Result<Experiment> {
        let e = Experiment {
            id: Uuid::new_v4(),
            name: name.to_string(),
            params,
            metrics,
            created_at: SystemTime::now(),
        };
        self.experiments.write().await.push(e.clone());
        Ok(e)
    }

    pub async fn list_experiments(&self) -> Result<Vec<Experiment>> {
        Ok(self.experiments.read().await.clone())
    }
}
