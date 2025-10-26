use axum::{
    extract::{Path, Query, State},
    response::Json,
    routing::{get, post},
    Router,
};
use common::{OrbStackError, Result};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower::ServiceBuilder;
use tower_http::cors::CorsLayer;
use tracing::info;

mod image_manager;
mod container_manager;
mod volume_manager;
mod network_manager;
mod vm_manager;

use image_manager::ImageManager;
use container_manager::ContainerManager;
use volume_manager::VolumeManager;
use network_manager::NetworkManager;
use vm_manager::VmManager;

#[derive(Clone)]
pub struct AppState {
    pub image_manager: Arc<RwLock<ImageManager>>,
    pub container_manager: Arc<RwLock<ContainerManager>>,
    pub volume_manager: Arc<RwLock<VolumeManager>>,
    pub network_manager: Arc<RwLock<NetworkManager>>,
    pub vm_manager: Arc<RwLock<VmManager>>,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    info!("Starting OrbStack daemon...");

    // Initialize managers
    let image_manager = Arc::new(RwLock::new(ImageManager::new().await?));
    let container_manager = Arc::new(RwLock::new(ContainerManager::new().await?));
    let volume_manager = Arc::new(RwLock::new(VolumeManager::new().await?));
    let network_manager = Arc::new(RwLock::new(NetworkManager::new().await?));
    let vm_manager = Arc::new(RwLock::new(VmManager::new().await?));

    let state = AppState {
        image_manager,
        container_manager,
        volume_manager,
        network_manager,
        vm_manager,
    };

    // Build the application router
    let app = Router::new()
        .route("/info", get(get_system_info))
        .route("/version", get(get_version))
        .route("/containers", get(list_containers))
        .route("/images", get(list_images))
        .route("/volumes", get(list_volumes))
        .route("/networks", get(list_networks))
        .layer(
            ServiceBuilder::new()
                .layer(CorsLayer::permissive())
        )
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 8080));
    info!("OrbStack daemon listening on {}", addr);

    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await
        .map_err(|e| OrbStackError::IoError(std::io::Error::new(
            std::io::ErrorKind::Other,
            e.to_string(),
        )))?;

    Ok(())
}

// Simple handlers that return JSON
async fn list_containers(
    State(state): State<AppState>,
) -> Json<Value> {
    let container_manager = state.container_manager.read().await;
    let containers = container_manager.list_containers(false).await.unwrap_or_default();
    Json(json!(containers))
}

async fn list_images(State(state): State<AppState>) -> Json<Value> {
    let image_manager = state.image_manager.read().await;
    let images = image_manager.list_images().await.unwrap_or_default();
    Json(json!(images))
}

async fn list_volumes(State(state): State<AppState>) -> Json<Value> {
    let volume_manager = state.volume_manager.read().await;
    let volumes = volume_manager.list_volumes().await.unwrap_or_default();
    Json(json!(volumes))
}

async fn list_networks(State(state): State<AppState>) -> Json<Value> {
    let network_manager = state.network_manager.read().await;
    let networks = network_manager.list_networks().await.unwrap_or_default();
    Json(json!(networks))
}

async fn get_system_info(State(state): State<AppState>) -> Json<Value> {
    let vm_manager = state.vm_manager.read().await;
    let info = vm_manager.get_system_info().await.unwrap_or_else(|_| json!({"error": "Failed to get system info"}));
    Json(info)
}

async fn get_version() -> Json<Value> {
    Json(json!({
        "version": "0.1.0",
        "api_version": "1.0",
        "git_commit": "unknown",
        "build_time": "unknown"
    }))
}