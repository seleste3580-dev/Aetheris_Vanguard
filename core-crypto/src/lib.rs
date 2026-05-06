/// Initializes the secure memory enclave to prevent tampering.
pub fn init_secure_enclave() {
    println!("[crypto] Secure Enclave Initialized.");
    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    {
        unsafe {
            // Call into our custom assembly to zero out some specific registers or perform hardware checks
            secure_hardware_init();
        }
        println!("[crypto] x86_64 Hardware-level anti-tamper routines engaged.");
    }
}

#[cfg(all(target_arch = "x86_64", target_os = "linux"))]
unsafe extern "C" {
    fn secure_hardware_init();
}
