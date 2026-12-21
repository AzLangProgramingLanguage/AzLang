use std::{path::PathBuf, process::Command};

use file_system::write_file;
use transpiler::Transpiler;
use validator::Validator;
use which::which;

use crate::{
    errors::{BackendError, CompilerError},
    parser,
    pipline::executer,
};

#[test]
fn dependencies_test() -> Result<(), CompilerError> {
    which("fasm").map_err(|_| CompilerError::Backend(BackendError::Fasm))?;
    which("as").map_err(|_| CompilerError::Backend(BackendError::BinUtils))?;
    which("ld").map_err(|_| CompilerError::Backend(BackendError::BinUtils))?;
    Ok(())
}
// #[test]
fn compile_print_hello_file() -> Result<(), CompilerError> {
    compile_file(format!(
        "
const str msg = \"Hello World\"
inline_asm \"mov rax,1\\nmov rdi,1\\nlea rsi,[msg]\\nmov rdx,msg_len\\nsyscall \""
    ))?;
    Ok(())
}

#[test]
fn compile_cli_app() -> Result<(), CompilerError> {
    compile_file(format!(
        "
const str msg = \"There is no any argument\"
const str file_not_found_msg = \"File not found\"
op get_arg_len(): int
    inline_asm \"mov rax,[rsp+8]\"
    return unsafe
op file_not_found(): void
    inline_asm \"mov rax,1
mov rdi,1
lea rsi,[file_not_found_msg]
mov rdx,file_not_found_msg_len
syscall
ret\"

get_arg_len()
inline_asm \"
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
\""
    ))?;
    Ok(())
}
fn compile_file(code: String) -> Result<(), CompilerError> {
    let parsed_program = parser(code)?;

    let mut validator = Validator::default();
    validator.functions = parsed_program.functions_contract;
    let validated = validator.validate(parsed_program.ast)?;
    let mut transpiler = Transpiler::default();
    let transpiled_code = transpiler.transpile_start(validated);
    let main_file = PathBuf::from("test.asm");
    write_file(&main_file, transpiled_code)?;
    executer("test", vec![]);
    assert_eq!(
        Command::new("./test")
            .status()
            .expect("Output error")
            .code()
            .expect("There is no error code"),
        0
    );
    Ok(())
}
//cargo test -- --test-threads=1
