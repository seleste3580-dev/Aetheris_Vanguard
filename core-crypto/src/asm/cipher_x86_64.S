.global secure_hardware_init
.type secure_hardware_init, @function

secure_hardware_init:
    push %rbp
    mov %rsp, %rbp
    push %rbx          # Save rbx (callee-saved register clobbered by cpuid)
    
    xor %rax, %rax
    cpuid
    
    pop %rbx           # Restore rbx
    pop %rbp
    ret
