import Foundation
import Virtualization

@main
struct VMHelper {
    static func main() async {
        print("OrbStack VM Helper starting...")
        
        do {
            let vm = try await createLinuxVM()
            try await startVM(vm)
        } catch {
            print("Error: \(error)")
            exit(1)
        }
    }
    
    static func createLinuxVM() async throws -> VZVirtualMachine {
        // Create VM configuration
        let config = VZVirtualMachineConfiguration()
        
        // Set platform
        let platform = VZGenericPlatformConfiguration()
        config.platform = platform
        
        // Set CPU and memory
        config.cpuCount = 4
        config.memorySize = 4 * 1024 * 1024 * 1024 // 4GB
        
        // Set boot loader
        let bootloader = VZLinuxBootLoader(kernelURL: URL(fileURLWithPath: "/path/to/kernel"))
        config.bootLoader = bootloader
        
        // Set network
        let networkDevice = VZVirtioNetworkDeviceConfiguration()
        networkDevice.attachment = VZNATNetworkDeviceAttachment()
        config.networkDevices = [networkDevice]
        
        // Set storage
        let diskImageURL = URL(fileURLWithPath: "/path/to/disk.img")
        let diskImageAttachment = try VZDiskImageStorageDeviceAttachment(
            url: diskImageURL,
            readOnly: false
        )
        let blockDevice = VZVirtioBlockDeviceConfiguration(attachment: diskImageAttachment)
        config.storageDevices = [blockDevice]
        
        // Validate configuration
        try config.validate()
        
        return VZVirtualMachine(configuration: config)
    }
    
    static func startVM(_ vm: VZVirtualMachine) async throws {
        print("Starting VM...")
        
        try await vm.start()
        
        print("VM started successfully")
        
        // Keep the helper running
        while true {
            try await Task.sleep(nanoseconds: 1_000_000_000) // 1 second
        }
    }
}
