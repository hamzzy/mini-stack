// swift-tools-version: 5.9
import PackageDescription

let package = Package(
    name: "VMHelper",
    platforms: [
        .macOS(.v13)
    ],
    products: [
        .executable(name: "vm-helper", targets: ["VMHelper"])
    ],
    dependencies: [],
    targets: [
        .executableTarget(
            name: "VMHelper",
            dependencies: []
        )
    ]
)
