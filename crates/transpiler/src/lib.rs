use parser::{
    self,
    ast::{Atom, Parameter},
    shared_ast::Type,
};
use std::{collections::HashMap, io::Write};
use validator::ast::{
    Ast::{self},
    Expr,
};
#[derive(Default, Debug)]
pub struct Transpiler {
    pub variables: Vec<HashMap<String, Expr>>,
    data: Vec<String>,
    stack: Vec<String>,
    labels: String,
    conditions: u64,
    includes: String,
}
impl Transpiler {
    fn transpile_program(&mut self, expressions: Vec<Ast>) -> String {
        let mut output = String::new();
        for ast in expressions {
            self.transpile_ast(ast, &mut output);
        }
        output
    }

    fn decl(&mut self, name: String, value: Expr) {
        match value {
            Expr::String(s) => self.string(Some(name), s),
            _ => todo!(),
        }
    }
    fn find_variable(&self, name: &String) -> &Expr {
        for var in self.variables.iter().rev() {
            if let Some(var) = var.get(name) {
                return var;
            }
        }
        println!("{name}");
        panic!("There is no any variable")
    }
    fn string(&mut self, var_name: Option<String>, mut val: String) {
        let variable_name = match var_name {
            Some(str) => str,
            None => String::from("azlang_data"),
        };
        let endcode: u8 = {
            if val.ends_with("\\n") {
                val.pop();
                val.pop();
                10 //BUG: Brooooooooooo
            } else {
                0
            }
        };
        self.data.push(format!(
            "{variable_name} db '{val}',{endcode} \n{variable_name}_len = $ - {variable_name}\n"
        ));
    }
    fn transpile_ast(&mut self, ast: Ast, output: &mut String) {
        match ast {
            Ast::Asm(expr) => {
                let mut asm = self.transpile_expr(expr);
                asm.push('\n');
                output.push_str(&asm);
            }
            Ast::Function { name, body, params } => {
                self.transpile_label(name, body, params);
            }
            Ast::Return(e) => {
                // self.transpile_expr(*e);
                output.push_str(&format!("ret\n"));
            }
            Ast::Decl { name, typ, value } => {
                self.decl(name.to_string(), value);
            }
            Ast::Expr(expr) => {
                output.push_str(&self.transpile_expr(expr));
            }

            _ => todo!(),
        }
    }
    fn transpile_expr(&mut self, expr: Expr) -> String {
        match expr {
            Expr::String(s) => s.replace("\\n", "\n"), //TODO: You don't Need this
            Expr::Number(num) => num.to_string(),
            Expr::VariableRef { name } => {
                // self.transpile_expr(name)
                todo!()
            }
            Expr::UnSafe => String::new(),
            Expr::Call { name, args } => {
                format!("call {}\n", *name)
            }
            other => {
                dbg!(other);
                todo!();
            }
        }
    }
    fn transpile_label(&mut self, name: Atom, body: Vec<Ast>, params: Vec<Parameter>) {
        self.labels.push_str(&format!("{}:\n", name));
        if body.is_empty() {
            self.labels.push_str(&String::from("ret\n"));
        }
        for b in body {
            let mut transpiled = String::new();
            self.transpile_ast(b, &mut transpiled);
            self.labels.push_str(&transpiled);
        }
    }

    pub fn transpile_start(&mut self, program: Vec<Ast>) -> String {
        let output = self.transpile_program(program);
        format!(
            "format ELF64 executable
segment readable executable
{}
entry main
{}main:
{output}
exit:
mov rax, 60
xor rdi, rdi
syscall
{}",
            self.data.join(""),
            self.labels,
            self.includes
        )
    }
    pub fn transpile_module(&mut self, module: &str, program: Vec<Ast>) -> String {
        String::new()
    }
}
mod tests;
