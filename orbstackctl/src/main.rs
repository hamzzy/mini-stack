use clap::{Parser, Subcommand};
use common::{CreateContainerRequest, CreateVolumeRequest, PortMapping, VolumeMount};
use reqwest::Client;
use serde_json;
use std::collections::HashMap;

#[derive(Parser)]
#[command(name = "orbstack")]
#[command(about = "A lightweight container runtime for macOS")]
#[command(version = "0.1.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Container management
    #[command(subcommand)]
    Container(ContainerCommands),
    
    /// Image management
    #[command(subcommand)]
    Image(ImageCommands),
    
    /// Volume management
    #[command(subcommand)]
    Volume(VolumeCommands),
    
    /// Network management
    #[command(subcommand)]
    Network(NetworkCommands),
    
    /// System information
    Info,
    
    /// System version
    Version,
}

#[derive(Subcommand)]
enum ContainerCommands {
    /// List containers
    #[command(alias = "ls")]
    List {
        /// Show all containers (including stopped)
        #[arg(short, long)]
        all: bool,
    },
    
    /// Create a new container
    Create {
        /// Container name
        #[arg(short, long)]
        name: String,
        
        /// Image to use
        #[arg(short, long)]
        image: String,
        
        /// Port mappings (format: host:container)
        #[arg(short, long)]
        ports: Vec<String>,
        
        /// Volume mounts (format: host:container)
        #[arg(short, long)]
        volumes: Vec<String>,
        
        /// Environment variables (format: KEY=VALUE)
        #[arg(short, long)]
        env: Vec<String>,
        
        /// Command to run
        #[arg(short, long)]
        command: Option<String>,
    },
    
    /// Start a container
    Start {
        /// Container ID or name
        container_id: String,
    },
    
    /// Stop a container
    Stop {
        /// Container ID or name
        container_id: String,
    },
    
    /// Delete a container
    #[command(alias = "rm")]
    Delete {
        /// Container ID or name
        container_id: String,
    },
    
    /// Show container logs
    Logs {
        /// Container ID or name
        container_id: String,
    },
    
    /// Execute command in running container
    Exec {
        /// Container ID or name
        container_id: String,
        
        /// Command to execute
        command: Vec<String>,
    },
}

#[derive(Subcommand)]
enum ImageCommands {
    /// List images
    #[command(alias = "ls")]
    List,
    
    /// Pull an image
    Pull {
        /// Image name (e.g., nginx:latest)
        image: String,
    },
    
    /// Delete an image
    #[command(alias = "rm")]
    Delete {
        /// Image ID or name
        image_id: String,
    },
}

#[derive(Subcommand)]
enum VolumeCommands {
    /// List volumes
    #[command(alias = "ls")]
    List,
    
    /// Create a volume
    Create {
        /// Volume name
        name: String,
        
        /// Volume driver
        #[arg(short, long, default_value = "local")]
        driver: String,
    },
    
    /// Delete a volume
    #[command(alias = "rm")]
    Delete {
        /// Volume ID or name
        volume_id: String,
    },
}

#[derive(Subcommand)]
enum NetworkCommands {
    /// List networks
    #[command(alias = "ls")]
    List,
    
    /// Create a network
    Create {
        /// Network name
        name: String,
        
        /// Network driver
        #[arg(short, long, default_value = "bridge")]
        driver: String,
    },
    
    /// Delete a network
    #[command(alias = "rm")]
    Delete {
        /// Network ID or name
        network_id: String,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let client = Client::new();
    let base_url = "http://127.0.0.1:8080";

    match cli.command {
        Commands::Container(cmd) => handle_container_command(cmd, &client, base_url).await?,
        Commands::Image(cmd) => handle_image_command(cmd, &client, base_url).await?,
        Commands::Volume(cmd) => handle_volume_command(cmd, &client, base_url).await?,
        Commands::Network(cmd) => handle_network_command(cmd, &client, base_url).await?,
        Commands::Info => {
            let response = client.get(&format!("{}/info", base_url)).send().await?;
            let info: serde_json::Value = response.json().await?;
            println!("{}", serde_json::to_string_pretty(&info)?);
        }
        Commands::Version => {
            let response = client.get(&format!("{}/version", base_url)).send().await?;
            let version: serde_json::Value = response.json().await?;
            println!("{}", serde_json::to_string_pretty(&version)?);
        }
    }

    Ok(())
}

async fn handle_container_command(
    cmd: ContainerCommands,
    client: &Client,
    base_url: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    match cmd {
        ContainerCommands::List { all } => {
            let url = if all {
                format!("{}/containers?all=true", base_url)
            } else {
                format!("{}/containers", base_url)
            };
            let response = client.get(&url).send().await?;
            let containers: serde_json::Value = response.json().await?;
            println!("{}", serde_json::to_string_pretty(&containers)?);
        }
        
        ContainerCommands::Create {
            name,
            image,
            ports,
            volumes,
            env,
            command,
        } => {
            let port_mappings: Vec<PortMapping> = ports
                .iter()
                .map(|p| {
                    let parts: Vec<&str> = p.split(':').collect();
                    PortMapping {
                        host_port: parts[0].parse().unwrap_or(0),
                        container_port: parts[1].parse().unwrap_or(0),
                        protocol: "tcp".to_string(),
                    }
                })
                .collect();

            let volume_mounts: Vec<VolumeMount> = volumes
                .iter()
                .map(|v| {
                    let parts: Vec<&str> = v.split(':').collect();
                    VolumeMount {
                        name: parts[0].to_string(),
                        host_path: parts[0].to_string(),
                        container_path: parts[1].to_string(),
                        read_only: false,
                    }
                })
                .collect();

            let mut environment = HashMap::new();
            for env_var in env {
                let parts: Vec<&str> = env_var.splitn(2, '=').collect();
                if parts.len() == 2 {
                    environment.insert(parts[0].to_string(), parts[1].to_string());
                }
            }

            let request = CreateContainerRequest {
                name,
                image,
                ports: port_mappings,
                volumes: volume_mounts,
                environment,
                command: command.map(|c| c.split_whitespace().map(|s| s.to_string()).collect()),
                working_dir: None,
            };

            let response = client
                .post(&format!("{}/containers/create", base_url))
                .json(&request)
                .send()
                .await?;
            let result: serde_json::Value = response.json().await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        
        ContainerCommands::Start { container_id } => {
            let response = client
                .post(&format!("{}/containers/{}/start", base_url, container_id))
                .send()
                .await?;
            let result: serde_json::Value = response.json().await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        
        ContainerCommands::Stop { container_id } => {
            let response = client
                .post(&format!("{}/containers/{}/stop", base_url, container_id))
                .send()
                .await?;
            let result: serde_json::Value = response.json().await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        
        ContainerCommands::Delete { container_id } => {
            let response = client
                .delete(&format!("{}/containers/{}", base_url, container_id))
                .send()
                .await?;
            let result: serde_json::Value = response.json().await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        
        ContainerCommands::Logs { container_id } => {
            let response = client
                .get(&format!("{}/containers/{}/logs", base_url, container_id))
                .send()
                .await?;
            let result: serde_json::Value = response.json().await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        
        ContainerCommands::Exec { container_id, command } => {
            // This would be implemented to execute commands in the container
            println!("Executing command {:?} in container {}", command, container_id);
        }
    }
    Ok(())
}

async fn handle_image_command(
    cmd: ImageCommands,
    client: &Client,
    base_url: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    match cmd {
        ImageCommands::List => {
            let response = client.get(&format!("{}/images", base_url)).send().await?;
            let images: serde_json::Value = response.json().await?;
            println!("{}", serde_json::to_string_pretty(&images)?);
        }
        
        ImageCommands::Pull { image } => {
            let parts: Vec<&str> = image.split(':').collect();
            let request = common::PullImageRequest {
                name: parts[0].to_string(),
                tag: parts.get(1).unwrap_or(&"latest").to_string(),
                registry: None,
            };
            
            let response = client
                .post(&format!("{}/images/pull", base_url))
                .json(&request)
                .send()
                .await?;
            let result: serde_json::Value = response.json().await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        
        ImageCommands::Delete { image_id } => {
            let response = client
                .delete(&format!("{}/images/{}", base_url, image_id))
                .send()
                .await?;
            let result: serde_json::Value = response.json().await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
    }
    Ok(())
}

async fn handle_volume_command(
    cmd: VolumeCommands,
    client: &Client,
    base_url: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    match cmd {
        VolumeCommands::List => {
            let response = client.get(&format!("{}/volumes", base_url)).send().await?;
            let volumes: serde_json::Value = response.json().await?;
            println!("{}", serde_json::to_string_pretty(&volumes)?);
        }
        
        VolumeCommands::Create { name, driver } => {
            let request = CreateVolumeRequest {
                name,
                driver,
                labels: HashMap::new(),
            };
            
            let response = client
                .post(&format!("{}/volumes/create", base_url))
                .json(&request)
                .send()
                .await?;
            let result: serde_json::Value = response.json().await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        
        VolumeCommands::Delete { volume_id } => {
            let response = client
                .delete(&format!("{}/volumes/{}", base_url, volume_id))
                .send()
                .await?;
            let result: serde_json::Value = response.json().await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
    }
    Ok(())
}

async fn handle_network_command(
    cmd: NetworkCommands,
    client: &Client,
    base_url: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    match cmd {
        NetworkCommands::List => {
            let response = client.get(&format!("{}/networks", base_url)).send().await?;
            let networks: serde_json::Value = response.json().await?;
            println!("{}", serde_json::to_string_pretty(&networks)?);
        }
        
        NetworkCommands::Create { name, driver } => {
            let request = common::CreateNetworkRequest {
                name,
                driver,
                subnet: None,
                gateway: None,
            };
            
            let response = client
                .post(&format!("{}/networks/create", base_url))
                .json(&request)
                .send()
                .await?;
            let result: serde_json::Value = response.json().await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        
        NetworkCommands::Delete { network_id } => {
            let response = client
                .delete(&format!("{}/networks/{}", base_url, network_id))
                .send()
                .await?;
            let result: serde_json::Value = response.json().await?;
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
    }
    Ok(())
}
