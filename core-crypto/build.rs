fn main() {
    // Only compile the assembly if we are on x86_64 linux
    #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
    {
        cc::Build::new()
            .file("src/asm/cipher_x86_64.S")
            .compile("cipher_asm");
        
        println!("cargo:rerun-if-changed=src/asm/cipher_x86_64.S");
    }
}
