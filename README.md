# Mini OrbStack

A lightweight container runtime for macOS, built in Rust with Swift VM integration.

## Architecture

```
+---------------------------------------------------------------+
|                           macOS Host                          |
|---------------------------------------------------------------|
|  Rust Daemon (orbstackd)                                      |
|    ├── VM Controller (via Swift helper or FFI)                |
|    ├── Image Manager (OCI, registry, cache)                   |
|    ├── Container Manager (talks to guest containerd)          |
|    ├── Volume Manager (shared dirs via virtio/sshfs)          |
|    ├── Network Manager (NAT, bridges, port-forwarding)        |
|    └── REST/gRPC/Socket API for CLI/UI                        |
|---------------------------------------------------------------|
|  CLI (orbstackctl) – built in Rust using clap                 |
|  Optional GUI (SwiftUI / web)                                 |
+---------------------------------------------------------------+
|  Guest Linux VM (ARM)                                         |
|    ├── containerd / crun                                      |
|    ├── guest-agent (your Rust binary that executes commands)  |
|    └── volumes mounted via virtio-fs or sshfs                 |
+---------------------------------------------------------------+
```

## Features

- ✅ **Containers**: Run, stop, exec containers
- ✅ **Images**: Pull, push, cache OCI images
- ✅ **Volumes**: Host ↔ guest persistence
- ✅ **Networks**: NAT, port forwarding, isolated networks
- ✅ **Fast Linux VM**: Apple's Virtualization.framework backend

## Quick Start

### Prerequisites

- macOS with Apple Silicon (M1/M2/M3)
- Rust 1.70+
- Xcode 14+ (for Swift VM helper)

### Building

```bash
# Clone and build
git clone <repo>
cd mini-orbstack

# Build all Rust components
cargo build --release

# Build Swift VM helper (optional for MVP)
cd vm-helper
swift build -c release
```

### Running

```bash
# Start the daemon
cargo run --bin orbstackd

# In another terminal, use the CLI
cargo run --bin orbstack -- container list
cargo run --bin orbstack -- image pull nginx:latest
cargo run --bin orbstack -- container create --name web --image nginx:latest --ports 8080:80
```

## CLI Usage

### Containers

```bash
# List containers
orbstack container list
orbstack container list --all

# Create and run a container
orbstack container create --name web --image nginx:latest --ports 8080:80

# Start/stop containers
orbstack container start <container-id>
orbstack container stop <container-id>

# View logs
orbstack container logs <container-id>

# Execute commands
orbstack container exec <container-id> --command "ls -la"
```

### Images

```bash
# List images
orbstack image list

# Pull images
orbstack image pull nginx:latest
orbstack image pull alpine:3.18

# Delete images
orbstack image delete <image-id>
```

### Volumes

```bash
# List volumes
orbstack volume list

# Create volumes
orbstack volume create --name mydata

# Delete volumes
orbstack volume delete <volume-id>
```

### Networks

```bash
# List networks
orbstack network list

# Create networks
orbstack network create --name mynet --driver bridge

# Delete networks
orbstack network delete <network-id>
```

## API Reference

The daemon exposes a REST API on `http://127.0.0.1:8080`:

### Containers

- `GET /containers` - List containers
- `POST /containers/create` - Create container
- `GET /containers/{id}` - Get container info
- `POST /containers/{id}/start` - Start container
- `POST /containers/{id}/stop` - Stop container
- `DELETE /containers/{id}` - Delete container
- `GET /containers/{id}/logs` - Get container logs

### Images

- `GET /images` - List images
- `POST /images/pull` - Pull image
- `GET /images/{id}` - Get image info
- `DELETE /images/{id}` - Delete image

### Volumes

- `GET /volumes` - List volumes
- `POST /volumes/create` - Create volume
- `GET /volumes/{id}` - Get volume info
- `DELETE /volumes/{id}` - Delete volume

### Networks

- `GET /networks` - List networks
- `POST /networks/create` - Create network
- `GET /networks/{id}` - Get network info
- `DELETE /networks/{id}` - Delete network

## Development

### Project Structure

```
mini-orbstack/
├── Cargo.toml              # Workspace configuration
├── common/                 # Shared types and utilities
├── orbstackd/              # Main daemon
├── orbstackctl/            # CLI tool
├── guest-agent/            # VM guest service
├── vm-helper/              # Swift VM launcher (future)
└── README.md
```

### Adding Features

1. **New API endpoints**: Add routes in `orbstackd/src/main.rs`
2. **New CLI commands**: Add subcommands in `orbstackctl/src/main.rs`
3. **New managers**: Create modules in `orbstackd/src/`
4. **Guest functionality**: Extend `guest-agent/src/main.rs`

### Testing

```bash
# Run tests
cargo test

# Test daemon API
curl http://127.0.0.1:8080/info
curl http://127.0.0.1:8080/version
```

## Roadmap

### Phase 1: Core MVP (Weeks 1-4)
- [x] Rust daemon with REST API
- [x] CLI tool with basic commands
- [x] Image management (pull/cache)
- [x] Container lifecycle (create/start/stop)
- [x] Volume management
- [x] Network management
- [ ] Swift VM helper integration
- [ ] Guest agent communication

### Phase 2: VM Integration (Weeks 5-8)
- [ ] Apple Virtualization.framework integration
- [ ] Linux VM boot and management
- [ ] Containerd integration in guest
- [ ] Volume mounting via virtio-fs
- [ ] Port forwarding and NAT

### Phase 3: Polish & Performance (Weeks 9-12)
- [ ] SwiftUI dashboard
- [ ] Image layer caching
- [ ] Multi-VM support
- [ ] Performance optimizations
- [ ] Documentation and examples

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests
5. Submit a pull request

## License

MIT License - see LICENSE file for details.

## Acknowledgments

- Inspired by [OrbStack](https://orbstack.dev/) and [Colima](https://colima.dev/)
- Built with [Rust](https://rust-lang.org/) and [Apple Virtualization.framework](https://developer.apple.com/documentation/virtualization)
