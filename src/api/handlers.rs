use actix_web::{web, HttpResponse, Responder};
use serde::Deserialize;
use crate::registry::InMemoryRegistry;
use crate::storage::ArtifactStorage;
use std::sync::Arc;
use bytes::Bytes;

#[derive(Deserialize)]
struct RegisterModel {
    name: String,
    version: String,
    checksum: Option<String>,
}

async fn register_model(state: web::Data<crate::api::server::AppState>, input: web::Json<RegisterModel>) -> impl Responder {
    match state.registry.register_model(&input.name, &input.version, input.checksum.clone()).await {
        Ok(meta) => HttpResponse::Ok().json(meta),
        Err(e) => HttpResponse::InternalServerError().body(format!("error: {}", e)),
    }
}

async fn list_models(state: web::Data<crate::api::server::AppState>) -> impl Responder {
    match state.registry.list_models().await {
        Ok(list) => HttpResponse::Ok().json(list),
        Err(e) => HttpResponse::InternalServerError().body(format!("error: {}", e)),
    }
}

async fn upload_artifact(state: web::Data<crate::api::server::AppState>, path: web::Path<String>, body: web::Bytes) -> impl Responder {
    let key = path.into_inner();
    let storage: Arc<dyn ArtifactStorage> = state.artifacts.clone();
    match storage.put(&key, Bytes::from(body)).await {
        Ok(_) => HttpResponse::Ok().body("ok"),
        Err(e) => HttpResponse::InternalServerError().body(format!("error: {}", e)),
    }
}

async fn get_artifact(state: web::Data<crate::api::server::AppState>, path: web::Path<String>) -> impl Responder {
    let key = path.into_inner();
    let storage: Arc<dyn ArtifactStorage> = state.artifacts.clone();
    match storage.get(&key).await {
        Ok(bytes) => HttpResponse::Ok().body(bytes),
        Err(e) => HttpResponse::InternalServerError().body(format!("error: {}", e)),
    }
}

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api")
            .route("/models", web::post().to(register_model))
            .route("/models", web::get().to(list_models))
            .route("/artifacts/{key}", web::put().to(upload_artifact))
            .route("/artifacts/{key}", web::get().to(get_artifact))
    );
}
