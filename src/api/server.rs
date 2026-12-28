use actix_web::{web, App, HttpServer};
use crate::registry::InMemoryRegistry;
use std::sync::Arc;
use crate::storage::local::LocalFilesystem;
use crate::storage::ArtifactStorage;
use tracing::info;

pub struct AppState {
    pub registry: InMemoryRegistry,
    pub artifacts: Arc<dyn ArtifactStorage>,
}

pub async fn run_server(addr: &str) -> std::io::Result<()> {
    let registry = InMemoryRegistry::new();
    let artifacts = Arc::new(LocalFilesystem::new("./data"));
    let state = web::Data::new(AppState { registry, artifacts });

    info!("Starting server at {}", addr);

    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .configure(crate::api::handlers::config)
    })
    .bind(addr)?
    .run()
    .await
}
