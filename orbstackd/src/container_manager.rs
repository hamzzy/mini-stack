use common::{
    Container, ContainerStatus, CreateContainerRequest, OrbStackError, Result,
};
use serde_json;
use std::collections::HashMap;
use tokio::fs;
use uuid::Uuid;
use tracing::info;

pub struct ContainerManager {
    containers: HashMap<String, Container>,
    logs_dir: std::path::PathBuf,
}

impl ContainerManager {
    pub async fn new() -> Result<Self> {
        let logs_dir = dirs::home_dir()
            .unwrap_or_else(|| std::path::PathBuf::from("/tmp"))
            .join(".orbstack")
            .join("containers")
            .join("logs");

        fs::create_dir_all(&logs_dir).await?;

        Ok(Self {
            containers: HashMap::new(),
            logs_dir,
        })
    }

    pub async fn list_containers(&self, all: bool) -> Result<Vec<Container>> {
        let containers: Vec<Container> = if all {
            self.containers.values().cloned().collect()
        } else {
            self.containers
                .values()
                .filter(|c| matches!(c.status, ContainerStatus::Running))
                .cloned()
                .collect()
        };
        Ok(containers)
    }

    pub async fn create_container(&mut self, request: CreateContainerRequest) -> Result<Container> {
        let container_id = Uuid::new_v4().to_string();
        
        let container = Container {
            id: container_id.clone(),
            name: request.name,
            image: request.image,
            status: ContainerStatus::Created,
            created_at: chrono::Utc::now(),
            ports: request.ports,
            volumes: request.volumes,
            environment: request.environment,
        };

        self.containers.insert(container_id, container.clone());
        Ok(container)
    }

    pub async fn get_container(&self, id: &str) -> Result<Container> {
        self.containers
            .get(id)
            .cloned()
            .ok_or_else(|| OrbStackError::ContainerNotFound(id.to_string()))
    }

    pub async fn start_container(&mut self, id: &str) -> Result<()> {
        if let Some(container) = self.containers.get_mut(id) {
            container.status = ContainerStatus::Running;
            Ok(())
        } else {
            Err(OrbStackError::ContainerNotFound(id.to_string()))
        }
    }

    pub async fn stop_container(&mut self, id: &str) -> Result<()> {
        if let Some(container) = self.containers.get_mut(id) {
            container.status = ContainerStatus::Stopped;
            Ok(())
        } else {
            Err(OrbStackError::ContainerNotFound(id.to_string()))
        }
    }

    pub async fn delete_container(&mut self, id: &str) -> Result<()> {
        self.containers
            .remove(id)
            .ok_or_else(|| OrbStackError::ContainerNotFound(id.to_string()))?;
        Ok(())
    }

    pub async fn get_container_logs(&self, id: &str) -> Result<String> {
        let log_file = self.logs_dir.join(format!("{}.log", id));
        
        if log_file.exists() {
            let logs = fs::read_to_string(log_file).await?;
            Ok(logs)
        } else {
            Ok("No logs available".to_string())
        }
    }

    pub async fn exec_command(&self, id: &str, command: Vec<String>) -> Result<String> {
        // This would communicate with the guest agent to execute commands
        // For now, we'll return a placeholder response
        Ok(format!("Executed command: {:?}", command))
    }
}
