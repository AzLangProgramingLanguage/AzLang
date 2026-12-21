format ELF64 executable
segment readable executable
msg db 'There is no any argument',0 
msg_len = $ - msg
file_not_found_msg db 'File not found',0 
file_not_found_msg_len = $ - file_not_found_msg

entry main
get_arg_len:
mov rax,[rsp+8]
ret
file_not_found:
mov rax,1
mov rdi,1
lea rsi,[file_not_found_msg]
mov rdx,file_not_found_msg_len
syscall
ret
main:
call get_arg_len

xor rdx,rdx
cmp rax,2
jl no_arg
mov rsi,[rsp+16]
len:
cmp byte [rsi+rdx],0
je remove
inc rdx
jmp len
remove:
mov rax,87
lea rdi, [rsi]
syscall
test rax,rax
js file_not_found
jmp exit
no_arg:
mov rax,1
mov rdi,1
lea rsi,[msg]
mov rdx,msg_len
syscall


exit:
mov rax, 60
xor rdi, rdi
syscall
