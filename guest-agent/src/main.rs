use axum::{
    extract::State,
    response::Json,
    routing::get,
    Router,
};
use common::{OrbStackError, Result};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::RwLock;

pub struct GuestAgent {
    status: String,
}

impl GuestAgent {
    pub fn new() -> Self {
        Self {
            status: "running".to_string(),
        }
    }

    pub async fn get_status(&self) -> Value {
        json!({
            "status": self.status,
            "message": "Guest agent is running"
        })
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    println!("Starting OrbStack guest agent...");

    let agent = Arc::new(RwLock::new(GuestAgent::new()));

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/status", get(get_status))
        .with_state(agent);

    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], 8081));
    println!("Guest agent listening on {}", addr);

    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await
        .map_err(|e| OrbStackError::IoError(std::io::Error::new(
            std::io::ErrorKind::Other,
            e.to_string(),
        )))?;

    Ok(())
}

async fn health_check() -> Json<Value> {
    Json(json!({"status": "healthy"}))
}

async fn get_status(State(agent): State<Arc<RwLock<GuestAgent>>>) -> Json<Value> {
    let agent = agent.read().await;
    Json(agent.get_status().await)
}