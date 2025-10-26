use common::{Image, OrbStackError, PullImageRequest, Result};
use serde_json;
use std::collections::HashMap;
use std::path::PathBuf;
use tokio::fs;
use uuid::Uuid;
use tracing::info;

pub struct ImageManager {
    cache_dir: PathBuf,
    images: HashMap<String, Image>,
}

impl ImageManager {
    pub async fn new() -> Result<Self> {
        let cache_dir = dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("/tmp"))
            .join(".orbstack")
            .join("images");

        // Create cache directory if it doesn't exist
        fs::create_dir_all(&cache_dir).await?;

        Ok(Self {
            cache_dir,
            images: HashMap::new(),
        })
    }

    pub async fn list_images(&self) -> Result<Vec<Image>> {
        Ok(self.images.values().cloned().collect())
    }

    pub async fn pull_image(&mut self, request: PullImageRequest) -> Result<Image> {
        let image_name = format!("{}/{}", 
            request.registry.unwrap_or_else(|| "docker.io".to_string()),
            request.name
        );

        info!("Pulling image: {}:{}", image_name, request.tag);

        // For now, we'll simulate pulling an image
        // In a real implementation, you'd use the OCI client to pull from registry
        let image_id = Uuid::new_v4().to_string();
        let image = Image {
            id: image_id.clone(),
            name: request.name,
            tag: request.tag,
            digest: "sha256:placeholder".to_string(),
            size: 1024 * 1024 * 100, // 100MB placeholder
            created_at: chrono::Utc::now(),
        };

        self.images.insert(image_id, image.clone());
        Ok(image)
    }

    pub async fn get_image(&self, id: &str) -> Result<Image> {
        self.images
            .get(id)
            .cloned()
            .ok_or_else(|| OrbStackError::ImageNotFound(id.to_string()))
    }

    pub async fn delete_image(&mut self, id: &str) -> Result<()> {
        self.images
            .remove(id)
            .ok_or_else(|| OrbStackError::ImageNotFound(id.to_string()))?;
        Ok(())
    }

    pub async fn save_image(&self, id: &str, path: &str) -> Result<()> {
        let image = self.get_image(id).await?;
        
        // In a real implementation, you'd save the image layers to a tar file
        let image_data = serde_json::to_string(&image)?;
        fs::write(path, image_data).await?;
        
        Ok(())
    }

    pub async fn load_image(&mut self, path: &str) -> Result<Image> {
        let image_data = fs::read_to_string(path).await?;
        let image: Image = serde_json::from_str(&image_data)?;
        
        self.images.insert(image.id.clone(), image.clone());
        Ok(image)
    }
}
