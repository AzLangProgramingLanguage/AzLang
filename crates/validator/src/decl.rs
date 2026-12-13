use std::rc::Rc;

use parser::{
    ast::{Atom, Expr},
    shared_ast::Type,
};

use crate::{
    Symbol, Validator,
    ast::Ast,
    errors::ValidatorError,
    expr::validate_expr,
    helper::{get_type, type_checking},
};

pub fn validate_decl(
    name: Atom,
    typ: Type,
    is_mutable: bool,
    value: Box<Expr>,
    ctx: &mut Validator,
) -> Result<Ast, ValidatorError> {
    if ctx.lookup_variable(&name).is_some() {
        return Err(ValidatorError::AlreadyDecl(name.to_string()));
    }

    let inferred = get_type(&value, ctx)?;
    type_checking(&typ, &inferred)?;
    ctx.declare_variable(
        name.clone(),
        Symbol {
            typ: inferred,
            is_used: false,
            is_mutable,
            is_changed: false,
        },
    );
    let value = validate_expr(*value, ctx)?;
    Ok(Ast::Decl { name, typ, value })
}

pub fn validate_assignment(
    ctx: &mut Validator,
    name: Atom,
    val: Box<Expr>,
) -> Result<(), ValidatorError> {
    let inferred = get_type(&val, ctx)?;
    let symbol = ctx.lookup_variable_mut_with_err(&name)?;
    symbol.is_changed = true;
    if !symbol.is_mutable {
        return Err(ValidatorError::AssignmentToImmutableVariable(
            name.to_string(),
        ));
    }

    // reconcile_type(symbol.typ, inferred)?;

    // let val = validate_expr(*value, ctx)?;
    Ok(())
}
