#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use crate::Transpiler;
    use parser::shared_ast::Type;
    use validator::ast::{Ast, Expr};

    //     #[test]
    //     fn transpile_a_variable() {
    //         let mut context = Transpiler::default();

    //         let program = Program {
    //             variables: HashMap::new(),
    //             expressions: vec![Ast::Decl {
    //                 name: Atom::from(String::from("a")),
    //                 typ: Type::Natural,
    //                 value: Box::new(validator::ast::Expr::Number(1)),
    //             }],
    //             functions: vec![],
    //         };
    //         assert_eq!(
    //             context.transpile_start(program),
    //             "format ELF64 executable\nsegment readable executable\n\nentry main\nmain:
    // mov rax, 60\nxor rdi, rdi\nsyscall\n"
    //         );
    //     }
    //     #[test]
    //     fn transpile_asm() {
    //         let mut context = Transpiler::default();

    //         let program = Program {
    //             variables: HashMap::new(),
    //             expressions: vec![Ast::Asm(Expr::String(String::from("Hello")))],
    //             functions: vec![],
    //         };
    //         assert_eq!(
    //             context.transpile_start(program),
    //             "format ELF64 executable\nsegment readable executable\n\nentry main\nmain:
    // Hello\nmov rax, 60\nxor rdi, rdi\nsyscall\n"
    //         );
    //     }
    //     #[test]
    //     fn transpile_function() {
    //         let mut context = Transpiler::default();

    //         let program = Program {
    //             variables: HashMap::new(),
    //             expressions: vec![],
    //             functions: vec![Function {
    //                 name: String::from("Hello"),
    //                 body: vec![],
    //                 params: vec![],
    //                 return_typ: Type::Void,
    //             }],
    //         };
    //         assert_eq!(
    //             context.transpile_start(program),
    //             "format ELF64 executable
    // segment readable executable\n\nentry main
    // Hello:
    // ret
    // main:
    // mov rax, 60\nxor rdi, rdi\nsyscall\n"
    //         );
    //         let program = Program {
    //             variables: HashMap::new(),
    //             expressions: vec![],
    //             functions: vec![Function {
    //                 name: String::from("Hello"),
    //                 body: vec![Ast::Return(Box::new(Expr::Number(5)))],
    //                 params: vec![],
    //                 return_typ: Type::Void,
    //             }],
    //         };
    //     }
    //     #[test]
    //     fn transpile_function_and_call() {
    //         let mut context = Transpiler::default();

    //         let program = Program {
    //             variables: HashMap::new(),
    //             expressions: vec![Ast::Expr(Expr::Call {
    //                 name: Box::new(Expr::String("Hello".to_string())),
    //                 args: vec![],
    //                 returned_type: Type::Void,
    //             })],
    //             functions: vec![Function {
    //                 name: String::from("Hello"),
    //                 body: vec![],
    //                 params: vec![],
    //                 return_typ: Type::Void,
    //             }],
    //         };
    //         assert_eq!(
    //             context.transpile_start(program),
    //             "format ELF64 executable
    // segment readable executable\n\nentry main
    // Hello:
    // ret
    // main:
    // call Hello
    // mov rax, 60\nxor rdi, rdi\nsyscall\n"
    //         );
    //     }
}
