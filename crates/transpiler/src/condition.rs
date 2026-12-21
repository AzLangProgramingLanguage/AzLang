use parser::ast::Operation;
use validator::ast::Expr;

pub fn transpile_condition(condition: Box<Expr>, output: &mut String) {
     match *condition {
         Expr::BinaryOp { left, right, op, return_type } => {
             match (*left,*right,op) {
                 (Expr::Number(a),Expr::Number(b),Operation::Less)=> {
                     output.push_str(&format!("cmp {a},{b}\njl no_arg")); //BUG:
                 }
                 _ => {}
             }
         }
         _ => {}
     }
}
