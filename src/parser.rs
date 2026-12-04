use crate::ast::*;
use crate::parser::ParseErrorType::*;
use crate::tokens::{Token, TokenStream, TokenType};
use std::fmt::{Display, Formatter, Result as FmtRslt};

trait OnErrorConsume {
    fn unwrap_push_or_consume(
        &mut self,
        tokens: &mut TokenStream,
        value: Result<impl IntoStatement, ParseError>,
    ) -> Result<(), ParseError>;
}

impl OnErrorConsume for Vec<Statement> {
    fn unwrap_push_or_consume(
        &mut self,
        tokens: &mut TokenStream,
        value: Result<impl IntoStatement, ParseError>,
    ) -> Result<(), ParseError> {
        let Err(e) = value else {
            self.push(value.unwrap().into_statement());
            return Ok(());
        };
        loop {
            let Some(t) = tokens.next() else {
                return Err(e);
            };
            match t.get_token_type() {
                TokenType::CloseBrace => return Err(e),
                TokenType::Semicolon => return Err(e),
                TokenType::Eof => return Err(e),
                _ => (),
            }
        }
    }
}

pub fn parser(mut tokens: TokenStream) -> Result<Vec<Statement>, Vec<ParseError>> {
    let mut errors = vec![];
    loop {
        match parse_statements(&mut tokens, false) {
            Ok(o) if errors.is_empty() => return Ok(o),
            Ok(_) => break,
            Err(e) => errors.push(e),
        }
    }
    Err(errors)
}

fn parse_statements(
    tokens: &mut TokenStream,
    in_block: bool,
) -> Result<Vec<Statement>, ParseError> {
    let mut statements = vec![];
    loop {
        let c = tokens.peek(1);
        let Some(c) = c else {
            return Ok(statements);
        };
        match c.get_token_type() {
            TokenType::Questionmark => {
                tokens.next();
                let value = parse_function_or_declare(tokens);
                statements.unwrap_push_or_consume(tokens, value)?;
            }
            TokenType::Identifier(id) => {
                let value = parse_function_call_or_reassign(id.clone(), tokens);
                statements.unwrap_push_or_consume(tokens, value)?;
            }
            TokenType::CloseBrace if in_block => {
                tokens.next();
                return Ok(statements);
            }
            TokenType::Semicolon => {
                tokens.next();
            }
            TokenType::Eof if in_block => return ParseError::from_token(&c, ExpectedCloseBrace),
            TokenType::Eof => return Ok(statements),
            _ => {
                let value = parse_expr(tokens, 0);
                statements.unwrap_push_or_consume(tokens, value)?;
            }
        }
    }
}

fn parse_function_call_or_reassign(
    id: String,
    tokens: &mut TokenStream,
) -> Result<Statement, ParseError> {
    let token = tokens.peek(2).expect("EOF got through type check");
    match token.get_token_type() {
        TokenType::Equals => todo!(),
        TokenType::PlusEqual => todo!(),
        TokenType::MinusEqual => todo!(),
        TokenType::MultiplyEqual => todo!(),
        TokenType::DivideEqual => todo!(),
        TokenType::ModuloEqual => todo!(),
        _ => return Ok(Statement::Expression(parse_expr(tokens, 0)?)),
    }
}

fn parse_function_or_declare(tokens: &mut TokenStream) -> Result<Statement, ParseError> {
    let err = ParseError::from_token(
        tokens.peek(1).expect("EOF got through type check"),
        ExpectedIdentifierDeclareFnVar,
    );
    let token = tokens.next().expect("EOF got through type check");
    let identifier = match token.get_token_type_consume() {
        TokenType::Identifier(x) => x,
        _ => return err,
    };
    let token = tokens.next().expect("EOF got through type check");
    match token.get_token_type() {
        TokenType::OpenSq => {
            let type_token = tokens
                .next()
                .expect("EOF got through sq bracket token check");
            let type_of = match Type::from_token(&type_token, false) {
                Some(t) => t,
                None => {
                    return ParseError::from_token(&type_token, InvalidTypeAnnotation);
                }
            };
            if let Some(close_sq_check) = tokens.next() {
                if close_sq_check.get_token_type() != &TokenType::CloseSq {
                    return ParseError::from_token(&close_sq_check, ExpectedCloseSqVarDec);
                }
            } else {
                panic!("EOF got through type annotation token check");
            };
            if let Some(equals_check) = tokens.next() {
                if equals_check.get_token_type() != &TokenType::Equals {
                    return ParseError::from_token(&equals_check, ExpectedEqualSign);
                }
            } else {
                panic!("EOF got through equals token check");
            };
            return parse_declare(tokens, type_of, identifier);
        }
        TokenType::Equals => {
            let mut idx = 1usize;
            let mut type_of = None;
            loop {
                let tplus1 = tokens.peek_clone(idx + 1);
                let token = tokens.peek(idx).expect("EOF got through check");
                let t = token.get_token_type();
                match t {
                    TokenType::Identifier(_)
                        if tplus1
                            .expect("EOF got through check")
                            .get_token_type_consume()
                            == TokenType::OpenParen =>
                    {
                        return ParseError::from_token(&token, CouldNotInferTypeOfDeclaredVar);
                    }
                    TokenType::Eof | TokenType::Semicolon if type_of.is_none() => {
                        return ParseError::from_token(&token, CouldNotInferTypeOfDeclaredVar);
                    }
                    TokenType::Semicolon => break,
                    TokenType::Eof => return ParseError::from_token(&token, ExpectedSemicolon),
                    _ => match Type::from_token(&token, true) {
                        Some(type_detected) => match type_of {
                            Some(t) if t != Type::Bol && type_detected == Type::Bol => {
                                type_of = Some(type_detected);
                            }
                            None => type_of = Some(type_detected),
                            _ => (),
                        },
                        None => (),
                    },
                }
                idx += 1;
            }
            return parse_declare(tokens, type_of.unwrap(), identifier);
        }
        TokenType::OpenParen => {
            let mut args_and_types = vec![];
            loop {
                let token = tokens
                    .next()
                    .expect("EOF got through open paren token check");
                if token.get_token_type() == &TokenType::CloseParen {
                    break;
                }
                let err = ParseError::from_token(&token, ExpectedIdentifierFnArgs);
                let identifier = match token.get_token_type_consume() {
                    TokenType::Identifier(id) => id,
                    _ => return err,
                };
                let token = tokens.next().expect("EOF got through token type check");
                match token.get_token_type() {
                    TokenType::OpenSq => (),
                    _ => return ParseError::from_token(&token, ExpectedOpenSq),
                }
                let type_of = tokens
                    .next()
                    .expect("EOF got through identifier token check");
                let Some(type_of) = Type::from_token(&type_of, false) else {
                    return ParseError::from_token(
                        &type_of,
                        ExpectedTypeAnnotationInFunctionDeclaration,
                    );
                };
                args_and_types.push((identifier, type_of));
                let token = tokens.next().expect("EOF got through token type check");
                match token.get_token_type() {
                    TokenType::CloseSq => (),
                    _ => return ParseError::from_token(&token, ExpectedCloseSqFnArgsTypes),
                }
                let token = tokens.peek(1).expect("EOF got through token type check");
                match token.get_token_type() {
                    TokenType::CloseParen => (),
                    TokenType::Comma => {
                        tokens.next();
                        let t = tokens.peek(1).expect("EOF got through token type check");
                        if !matches!(t.get_token_type(), TokenType::Identifier(_)) {
                            return ParseError::from_token(&t, ExpectedIdentifierAfterComma);
                        }
                    }
                    _ => return ParseError::from_token(token, ExpectedCloseParenOrComma),
                }
            }
            let token = tokens.next().expect("EOF got through type token check");
            let return_type = match token.get_token_type() {
                TokenType::OpenSq => {
                    let type_token = tokens.next().expect("EOF got through open sq token check");
                    let Some(type_of) = Type::from_token(&type_token, false) else {
                        return ParseError::from_token(
                            &type_token,
                            ExpectedTypeAnnotationForReturnType,
                        );
                    };
                    let close_sq_check = tokens.next().expect("EOF got through type token check");
                    if close_sq_check.get_token_type() != &TokenType::CloseSq {
                        return ParseError::from_token(&close_sq_check, ExpectedCloseSqFnRet);
                    }
                    let open_brace_check =
                        tokens.next().expect("EOF got through close sq token check");
                    if open_brace_check.get_token_type() != &TokenType::OpenBrace {
                        return ParseError::from_token(&open_brace_check, ExpectedOpenBrace);
                    }
                    Some(type_of)
                }
                TokenType::OpenBrace => None,
                _ => return ParseError::from_token(&token, ExpectedOpenSqOrOpenBrace),
            };
            return Ok(Statement::Fn {
                then_do: Box::new(Statement::Block(parse_statements(tokens, true)?)),
                identifier,
                arguments: args_and_types,
                return_type,
            });
        }
        _ => {
            return ParseError::from_token(&token, ExpectedEqualSignOrOpenParenOrOpenSq);
        }
    }
}

fn parse_function_call(tokens: &mut TokenStream, id: String) -> Result<Expression, ParseError> {
    let mut exprs = vec![];
    let t = tokens.peek(1).expect("EOF got through type check");
    if t.get_token_type() == &TokenType::CloseParen {
        tokens.next();
        return Ok(Expression::FnCall {
            identifier: id,
            arguments: exprs,
        });
    }
    loop {
        exprs.push(parse_expr(tokens, 0)?);
        let t = tokens.next().expect("EOF got through type check");
        match t.get_token_type() {
            TokenType::Comma => (),
            TokenType::CloseParen => break,
            _ => return ParseError::from_token(&t, ExpectedCloseParenOrCommaFunctionCall),
        }
    }
    Ok(Expression::FnCall {
        identifier: id,
        arguments: exprs,
    })
}

fn parse_expr(tokens: &mut TokenStream, min_bp: u8) -> Result<Expression, ParseError> {
    let revert_token = tokens.peek_clone(1).expect("EOF got through type check");
    let error = ParseError::from_token(&revert_token, UnexpectedTokenInExpression);
    let mut left: Expression = match tokens.next() {
        Some(t) => match t.get_token_type_consume() {
            TokenType::Exclamationmark => Expression::Unary {
                op: UnaryOp::Not,
                expression: Box::new(parse_expr(tokens, 7)?),
            },
            TokenType::Minus => Expression::Unary {
                op: UnaryOp::Neg,
                expression: Box::new(parse_expr(tokens, 7)?),
            },
            TokenType::OpenParen => {
                let e = parse_expr(tokens, 0)?;
                let t = tokens.next().expect("EOF got through type check");
                if t.get_token_type() != &TokenType::CloseParen {
                    return ParseError::from_token(&t, ExpectedCloseParenInExpr);
                }
                e
            }
            TokenType::Number(n) => Expression::Number(n),
            TokenType::Decimal(d) => Expression::Decimal(d),
            TokenType::Bool(b) => Expression::Bool(b),
            TokenType::Identifier(x) => {
                let t = tokens.peek(1).expect("EOF got through token type check");
                match t.get_token_type() {
                    TokenType::OpenParen => {
                        tokens.next();
                        parse_function_call(tokens, x)?
                    }
                    _ => Expression::Identifier(x),
                }
            }
            TokenType::Eof => {
                tokens.add_eof();
                return error;
            }
            _ => {
                tokens.add_token(revert_token);
                return error;
            }
        },
        None => unreachable!(),
    };
    loop {
        match tokens.peek(1) {
            Some(t) => {
                let bind: (u8, BinaryOp) = match t.get_token_type() {
                    TokenType::Minus => (5, BinaryOp::Subtract),
                    TokenType::Plus => (5, BinaryOp::Add),
                    TokenType::Multiply => (6, BinaryOp::Multiply),
                    TokenType::Divide => (6, BinaryOp::Divide),
                    TokenType::Modulo => (6, BinaryOp::Modulo),
                    TokenType::IsEqualTo => (3, BinaryOp::Eq),
                    TokenType::IsNotEqualTo => (3, BinaryOp::NotEq),
                    TokenType::IsGreaterThan => (4, BinaryOp::Greater),
                    TokenType::IsGreaterThanOrEqualTo => (4, BinaryOp::GreaterEq),
                    TokenType::IsLessThan => (4, BinaryOp::Less),
                    TokenType::IsLessThanOrEqualTo => (4, BinaryOp::LessEq),
                    TokenType::Or => (1, BinaryOp::Or),
                    TokenType::And => (2, BinaryOp::And),
                    _ => break,
                };
                if min_bp >= bind.0 {
                    break;
                }
                tokens.next();
                let right = parse_expr(tokens, bind.0)?;
                left = Expression::Binary {
                    op: bind.1,
                    expression0: Box::new(left),
                    expression1: Box::new(right),
                };
            }
            None => break,
        }
    }
    Ok(left)
}

fn parse_declare(
    tokens: &mut TokenStream,
    type_of: Type,
    identifier: String,
) -> Result<Statement, ParseError> {
    let value = parse_expr(tokens, 0)?;
    let token = tokens.next().expect("EOF got through token check");
    if token.get_token_type() != &TokenType::Semicolon {
        return ParseError::from_token(&token, ExpectedSemicolon);
    }
    Ok(Statement::Declare {
        identifier,
        value,
        type_of,
    })
}

#[derive(Debug)]
pub struct ParseError {
    type_of: ParseErrorType,
    line_number: u64,
    char_number: u64,
    token_type: TokenType,
}
impl ParseError {
    fn from_token<T>(token: &Token, error: ParseErrorType) -> Result<T, Self> {
        Err(ParseError {
            type_of: error,
            line_number: token.get_line(),
            char_number: token.get_char(),
            token_type: token.clone().get_token_type_consume(),
        })
    }
}
impl Display for ParseError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtRslt {
        write!(
            f,
            "Parse Error: {} in line {}:{}, found token type: '{}'",
            self.type_of, self.line_number, self.char_number, self.token_type
        )
    }
}

#[derive(Debug)]
pub enum ParseErrorType {
    ExpectedIdentifierFnArgs,
    ExpectedIdentifierDeclareFnVar,
    ExpectedTypeAnnotationForReturnType,
    ExpectedTypeAnnotationInFunctionDeclaration,
    ExpectedEqualSignOrOpenParenOrOpenSq,
    ExpectedOpenSqOrOpenBrace,
    ExpectedOpenSq,
    ExpectedEqualSign,
    ExpectedCloseSqVarDec,
    ExpectedCloseSqFnArgsTypes,
    ExpectedCloseSqFnRet,
    ExpectedCloseParenInExpr,
    ExpectedCloseParenOrComma,
    ExpectedCloseBrace,
    ExpectedOpenBrace,
    ExpectedSemicolon,
    ExpectedIdentifierAfterComma,
    ExpectedCloseParenOrCommaFunctionCall,
    UnexpectedTokenInExpression,
    InvalidTypeAnnotation,
    CouldNotInferTypeOfDeclaredVar,
}
impl Display for ParseErrorType {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtRslt {
        let s = match self {
            ExpectedIdentifierFnArgs => {
                "Expected identifier or ')' in function declaration ( ?x( >>> y <<< [num] >>> ) <<< {} )"
            }
            ExpectedIdentifierDeclareFnVar => {
                "Expected identifier when declaring a function or variable ( ? >>> x <<< = 10; ) ( ? >>> x <<< () {} )"
            }
            ExpectedTypeAnnotationInFunctionDeclaration => {
                "Expected type annotation for function arguments ( ?x(y[ >>> num <<< ]) {} )"
            }
            ExpectedTypeAnnotationForReturnType => {
                "Expected type annotation for the return type ( ?x() >>> [num] <<< {} )"
            }
            ExpectedEqualSignOrOpenParenOrOpenSq => {
                "Expected '=', '(' or '[' in function or variable declaration ( ?x >>> [ <<< num] >>> = <<< 10; ) ( ?x >>> ( <<< ) {} )"
            }
            ExpectedOpenSqOrOpenBrace => {
                "Expected type annotation ( ?x() >>> [ <<< num] {} ) or function block ( ?x() >>> { <<< } )"
            }
            ExpectedOpenSq => {
                "Expected type annotation in function declaration ( ?x(y >>> [ <<< num]) {}; )"
            }
            ExpectedEqualSign => "Expected '=' in variable declaration ( ?x [num] >>> = <<< 10; )",
            ExpectedCloseSqVarDec => {
                "Expected ']' in variable declaration ( ?x [num >>> ] <<< = 10; )"
            }
            ExpectedCloseSqFnArgsTypes => {
                "Expected ']' in function argument declaration ( ?x(y[num >>> ] <<< ) {} )"
            }
            ExpectedCloseSqFnRet => {
                "Expected ']' in function return type ( ?x() [num >>> ] <<< {} )"
            }
            ExpectedCloseParenInExpr => "Expected ')' in expression ( 10 * (3 + 3 >>> ) <<< )",
            ExpectedCloseParenOrComma => {
                "Expected ')' or ',' in function declaration ( ?x(y[num] >>> ) <<< {} ) ( ?x(y[num] >>> , <<< z[num]) {} )"
            }
            ExpectedCloseBrace => "Expected '}' in function declaration ( ?x() { >>> } <<< )",
            ExpectedOpenBrace => "Expected '{' in function declaration ( ?x() >>> { <<< } )",
            ExpectedSemicolon => "Expected ';' in variable declaration ( ?x = 10 >>> ; <<< )",
            UnexpectedTokenInExpression => "Unexpected token in expression",
            InvalidTypeAnnotation => {
                "Expected type annotation in variable declaration ( ?x [ >>> num <<< ] = 10; )"
            }
            CouldNotInferTypeOfDeclaredVar => {
                "Could not infer type of declared variable. Please include a type annotation"
            }
            ExpectedCloseParenOrCommaFunctionCall => {
                "Expected ')' or ',' in function call ( x(10 >>> ) <<< ) ( x(10 >>> , <<< 3) )"
            }
            ExpectedIdentifierAfterComma => {
                "Expected variable after comma in function declaration ( ?x(y[num], >>> z <<< [num]) {} )"
            }
        };
        write!(f, "{}", s)
    }
}
