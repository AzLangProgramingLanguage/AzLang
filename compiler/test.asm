format ELF64 executable
segment readable executable

entry main
main:
mov rax, 60
xor rdi, rdi
syscall
