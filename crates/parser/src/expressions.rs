use crate::{
    ParsedProgram,
    ast::{Expr, FunctionContract, Operation, Statement},
    binary_op::{parse_expression, parse_statement},
    errors::ParserError,
    function::parse_function_def,
    identifier::parse_identifier,
    literal_parse::literals_parse,
    template::parse_template_string_expr,
};
use tokenizer::{
    iterator::{SpannedToken, Tokens},
    tokens::Token,
};

pub fn parse_expression_block(tokens: &mut Tokens) -> Result<ParsedProgram, ParserError> {
    let mut program = ParsedProgram::default();
    while let Some(token) = tokens.peek() {
        match token {
            SpannedToken {
                token: Token::Newline,
                ..
            } => {
                tokens.next();
                continue;
            }

            SpannedToken {
                token: Token::StringLiteral(_),
                ..
            }
            | SpannedToken {
                token: Token::Number(_),
                ..
            }
            | SpannedToken {
                token: Token::Float(_),
                ..
            } => {
                return Err(ParserError::NotUserDirectValue);
            }
            SpannedToken {
                token: Token::Import,
                ..
            } => {
                tokens.next();
                match tokens.next() {
                    Some(SpannedToken {
                        token: Token::Identifier(s),
                        ..
                    }) => {
                        program.modules.push(s);
                    }
                    Some(other) => {
                        return Err(ParserError::ExpectedToken(
                            Token::Identifier("library".to_string()),
                            other.token,
                        ));
                    }
                    None => {
                        return Err(ParserError::ExpectedToken(
                            Token::Identifier("library".to_string()),
                            Token::Eof,
                        ));
                    }
                }
            }

            SpannedToken {
                token: Token::Eof, ..
            } => {
                break;
            }

            SpannedToken {
                token: Token::FunctionDef,
                ..
            } => {
                let (name, body, return_typ, params) = parse_function_def(tokens)?;
                program.ast.push(Statement::FunctionDef {
                    name: name.clone(),
                    body,
                });
                program
                    .functions_contract
                    .insert(name, FunctionContract { return_typ, params });
            }

            _ => {
                let expr = parse_statement(tokens)?;
                program.ast.push(expr);
            }
        }
    }
    Ok(program)
}

pub fn parse_single_expr(tokens: &mut Tokens) -> Result<Expr, ParserError> {
    let token = tokens.next().ok_or(ParserError::UnexpectedEOF)?;
    match token {
        SpannedToken {
            token: Token::StringLiteral(_),
            ..
        } => literals_parse(token, tokens),
        SpannedToken {
            token: Token::Float(_num),
            ..
        } => literals_parse(token, tokens),
        SpannedToken {
            token: Token::UnSafe,
            span,
        } => Ok(Expr::UnSafe),
        SpannedToken {
            token: Token::Number(_num),
            ..
        } => literals_parse(token, tokens),
        SpannedToken {
            token: Token::True, ..
        } => Ok(Expr::Bool(true)),
        SpannedToken {
            token: Token::False,
            ..
        } => Ok(Expr::Bool(false)),

        SpannedToken {
            token: Token::Break,
            ..
        } => Ok(Expr::Break),
        SpannedToken {
            token: Token::Comment(s),
            ..
        } => Ok(Expr::Comment(s.clone())),

        SpannedToken {
            token: Token::Continue,
            ..
        } => Ok(Expr::Continue),

        SpannedToken {
            token: Token::Backtick,
            ..
        } => parse_template_string_expr(tokens),
        SpannedToken {
            token: Token::Identifier(s),
            ..
        } => parse_identifier(tokens, s.to_string()),

        SpannedToken {
            token: Token::ListStart,
            ..
        } => literals_parse(token, tokens),

        SpannedToken {
            token: Token::Subtract,
            ..
        } => {
            let expr = parse_single_expr(tokens)?;
            match expr {
                Expr::Number(i) => Ok(Expr::Number(-i)),
                Expr::Float(f) => Ok(Expr::Float(-f)),
                Expr::VariableRef { name } => Ok(Expr::BinaryOp {
                    left: Box::new(Expr::Number(-1)),
                    right: Box::new(Expr::VariableRef { name }),
                    op: crate::ast::Operation::Multiply,
                }),
                _ => Err(ParserError::UnexpectedEOF),
            }
        }
        SpannedToken {
            token: Token::Not, ..
        } => {
            let expr = parse_single_expr(tokens)?;
            Ok(Expr::UnaryOp {
                op: Operation::Not,
                expr: Box::new(expr),
            })
        }

        other => Err(ParserError::UnexpectedToken(other.span, other.token)),
    }
}
