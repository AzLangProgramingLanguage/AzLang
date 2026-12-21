use std::collections::HashMap;

use parser::{
    ast::{
        Expr::{self, VariableRef},
        Operation, Statement,
    },
    shared_ast::{StringEnum, Type},
};

use crate::{
    Symbol, Validator,
    ast::Ast,
    decl::{validate_assignment, validate_decl},
    errors::ValidatorError,
    expr::validate_expr,
};
pub fn get_type(value: &Expr, ctx: &Validator) -> Result<Type, ValidatorError> {
    match value {
        Expr::Number(_) => Ok(Type::Integer),
        Expr::TemplateString(_) => Ok(Type::String(StringEnum::DynamicString)),
        Expr::UnaryOp { op, expr } => {
            get_type(expr, ctx)?;
            match *op {
                Operation::Subtract => Ok(Type::Integer),
                Operation::Not => Ok(Type::Bool),
                _ => Err(ValidatorError::UnknownType(format!("unary op {op:?}"))),
            }
        }
        Expr::UnSafe => Ok(Type::Any),
        Expr::Bool(_) => Ok(Type::Bool),
        Expr::Float(_) => Ok(Type::Float),
        Expr::String(_) => Ok(Type::String(StringEnum::LiteralString)),
        Expr::List(items) => {
            if items.is_empty() {
                return Ok(Type::Array(Box::new(Type::Any)));
            }
            let item_type = get_type(&items[0], ctx)?;
            for item in &items[1..] {
                let t = get_type(item, ctx)?;
                if t != item_type {
                    return Err(ValidatorError::TypeMismatch {
                        expected: item_type.clone(),
                        found: t,
                    });
                }
            }
            Ok(Type::Array(Box::new(item_type)))
        }
        Expr::Index {
            target: _,
            index: _,
            target_type,
        } => Ok(target_type.clone()),
        Expr::VariableRef { name } => {
            if let Some(s) = ctx.lookup_variable(name) {
                return Ok(s.typ.clone()); //Type Clone 1
            }
            if ctx.functions.contains_key(name) {
                return Ok(Type::Function);
            }
            Err(ValidatorError::UndefinedVariable(name.to_string()))
        }
        Expr::StructInit { name, .. } => Err(ValidatorError::UnknownStruct(name.to_string())),
        Expr::Call { name, .. } => match &**name {
            VariableRef { name } => {
                if let Some(func) = ctx.functions.get(name) {
                    Ok(func.return_typ.clone())
                } else {
                    Err(ValidatorError::FunctionNotFound(name.to_string()))
                }
            }
            _ => Err(ValidatorError::InvalidFunctionCall(format!(" {name:?}"))),
        },
        Expr::BinaryOp { left, right, op } => {
            let left_type = get_type(left, ctx)?;
            let right_type = get_type(right, ctx)?;

            match *op {
                Operation::Equal
                | Operation::NotEqual
                | Operation::Less
                | Operation::LessEqual
                | Operation::Greater
                | Operation::GreaterEqual => Ok(Type::Bool),

                Operation::And | Operation::Or => {
                    expect_type(Type::Bool, &left_type)?;
                    expect_type(Type::Bool, &right_type)?;
                    Ok(Type::Bool)
                }

                Operation::Add
                | Operation::Subtract
                | Operation::Multiply
                | Operation::Divide
                | Operation::Modulo => resolve_arithmetic_type(&left_type, &right_type, *op),

                _ => Err(ValidatorError::UnknownType(format!(
                    "unknown binary op {op:?}"
                ))),
            }
        }
        Expr::Void => Ok(Type::Void),
        Expr::Char(_) => Ok(Type::Char),
        Expr::DynamicString(_) => Ok(Type::String(StringEnum::DynamicString)),
        Expr::Time(_) => Ok(Type::Void),
        Expr::Comment(_) => Ok(Type::Void),
        Expr::Break | Expr::Continue => Ok(Type::Void),
        _ => Err(ValidatorError::UnknownType(format!(
            "unknown expr {value:?}"
        ))),
    }
}

pub fn validate_body<'a>(
    body: Vec<Statement>,
    ctx: &mut Validator,
) -> Result<Vec<Ast>, ValidatorError> {
    let mut validated_body: Vec<Ast> = vec![];
    for stmt in body {
        match stmt {
            Statement::Decl {
                name,
                typ,
                is_mutable,
                value,
            } => {
                validated_body.push(validate_decl(name, typ, is_mutable, value, ctx)?);
            }
            Statement::FunctionDef { name, body: fnbody } => {
                let mut scope = HashMap::new();
                let function = ctx.functions.get(&name).unwrap();

                for param in &function.params {
                    scope.insert(
                        param.name.clone(),
                        Symbol {
                            typ: param.typ.clone(),
                            is_mutable: param.is_pointer,
                            is_used: false,
                            is_changed: false,
                        },
                    );
                }

                ctx.variables.push(scope);
                validated_body.push(Ast::Function {
                    name,
                    body: validate_body(fnbody, ctx)?,
                    params: vec![], //BUG: Params
                });
                ctx.variables.pop();
            }

            Statement::Assignment { name, value } => {
                validate_assignment(ctx, name, value)?;
            }
            Statement::Expr(expr) => {
                validated_body.push(Ast::Expr(validate_expr(expr, ctx)?));
                
            }
            Statement::Return(e) => {
                //BUG: There is no typecheckign
                validated_body.push(Ast::Return(Box::new(validate_expr(*e, ctx)?)));
            }
            Statement::Asm(expr) => {
                validated_body.push(Ast::Asm(validate_expr(expr, ctx)?));
            }
            other => {
                todo!("{other:?} isn't implemented yet")
            }
        }
    }
    Ok(validated_body)
}
pub fn type_checking(left: &Type, right: &Type) -> Result<(), ValidatorError> {
    match (left, right) {
        (Type::Any, _) => Ok(()),
        (_, Type::Any) => Ok(()),
        (Type::String(StringEnum::LiteralString), Type::String(StringEnum::LiteralString)) => {
            Ok(())
        }

        (expected, other) if expected != other => Err(ValidatorError::TypeMismatch {
            expected: expected.clone(),
            found: other.clone(),
        }),
        _ => Ok(()),
    }
}

fn resolve_arithmetic_type(
    left: &Type,
    right: &Type,
    op: Operation,
) -> Result<Type, ValidatorError> {
    match (left, right) {
        // String concatenation is only allowed with Add
        (Type::String(_), Type::String(_)) if op == Operation::Add => {
            Ok(Type::String(StringEnum::DynamicString))
        }

        // Other arithmetic operations on strings are forbidden
        (Type::String(_), _) | (_, Type::String(_)) => Err(ValidatorError::InvalidOperation {
            op,
            left: left.clone(),
            right: right.clone(),
        }),

        // Same types
        (Type::Integer, Type::Integer) => Ok(Type::Integer),
        (Type::Natural, Type::Natural) => Ok(Type::Natural),
        (Type::Float, Type::Float) => Ok(Type::Float),

        // Float + Integer mix → Float
        (Type::Float, Type::Integer) | (Type::Integer, Type::Float) => Ok(Type::Float),

        // Everything else — type mismatch
        (l, r) => Err(ValidatorError::TypeMismatch {
            expected: l.clone(),
            found: r.clone(),
        }),
    }
}

/// Checks whether the type matches the expected type.
#[inline]
fn expect_type(expected: Type, found: &Type) -> Result<(), ValidatorError> {
    if *found != expected {
        Err(ValidatorError::TypeMismatch {
            expected,
            found: found.clone(),
        })
    } else {
        Ok(())
    }
}
