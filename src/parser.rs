use crate::parser::ParseErrorType::*;
use crate::tokens::{Token, TokenType};
use std::fmt::{Display, Formatter, Result as FmtRslt};
use std::iter::Peekable;
use std::vec::IntoIter;

pub fn parser(tokens: Vec<Token>) -> Result<Vec<Statement>, ParseError> {
    let mut tokens = tokens.into_iter().peekable();
    parse_statements(&mut tokens, false)
}

fn parse_statements(
    tokens: &mut Peekable<IntoIter<Token>>,
    in_block: bool,
) -> Result<Vec<Statement>, ParseError> {
    let mut statements = vec![];
    loop {
        let c = tokens.next().expect("No EOF in stream");
        match c.get_token_type() {
            TokenType::Questionmark => {
                statements.push(parse_function_or_declare(tokens)?);
            }
            TokenType::Identifier(id) => {
                statements.push(parse_function_call_or_reassign(id.clone(), tokens)?);
            }
            TokenType::Eof if in_block => return ParseError::from_token(&c, ExpectedCloseBrace),
            TokenType::Eof => return Ok(statements),
            _ => return ParseError::from_token(&c, UnexpectedToken),
        }
    }
}

fn parse_function_call_or_reassign(
    id: String,
    tokens: &mut Peekable<IntoIter<Token>>,
) -> Result<Statement, ParseError> {
    todo!()
}

fn parse_function_or_declare(
    tokens: &mut Peekable<IntoIter<Token>>,
) -> Result<Statement, ParseError> {
    let err = ParseError::from_token(
        tokens.peek().expect("EOF got through type check"),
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
            let type_of = match Type::from_token(&type_token) {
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
            let token = tokens.peek().expect("EOF got through equals token check");
            let type_of = match Type::from_token(&token) {
                Some(t) => t,
                None => {
                    let mut tokens_for_type_check = tokens.clone();
                    loop {
                        let token = tokens_for_type_check.next().expect("EOF got through check");
                        match token.get_token_type() {
                            TokenType::Number(_) => {
                                break Type::Num;
                            }
                            TokenType::Bool(_) => {
                                break Type::Bol;
                            }
                            TokenType::Decimal(_) => {
                                break Type::Dec;
                            }
                            TokenType::Eof | TokenType::Semicolon => {
                                return ParseError::from_token(
                                    &token,
                                    CouldNotInferTypeOfDeclaredVar,
                                );
                            }
                            _ => (),
                        }
                    }
                }
            };
            return parse_declare(tokens, type_of, identifier);
        }
        TokenType::OpenParen => {
            let mut args_and_types = vec![];
            loop {
                let token = tokens
                    .next()
                    .expect("EOF got through open paren token check");
                if token.get_token_type() == &TokenType::CloseParen {
                    break;
                } else if !matches!(token.get_token_type(), TokenType::Identifier(_)) {
                    return ParseError::from_token(&token, ExpectedIdentifierFnArgs);
                }
                let identifier = match token.get_token_type_consume() {
                    TokenType::Identifier(id) => id,
                    _ => unreachable!(),
                };
                let token = tokens.next().expect("EOF got through token type check");
                match token.get_token_type() {
                    TokenType::OpenSq => (),
                    _ => return ParseError::from_token(&token, ExpectedOpenSq),
                }
                let type_of = tokens
                    .next()
                    .expect("EOF got through identifier token check");
                let Some(type_of) = Type::from_token(&type_of) else {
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
                let token = tokens.peek().expect("EOF got through token type check");
                match token.get_token_type() {
                    TokenType::CloseParen => (),
                    TokenType::Comma => {
                        tokens.next();
                    }
                    _ => return ParseError::from_token(token, ExpectedCloseParenOrComma),
                }
            }
            let token = tokens.next().expect("EOF got through type token check");
            let return_type = match token.get_token_type() {
                TokenType::OpenSq => {
                    let type_token = tokens.next().expect("EOF got through open sq token check");
                    let Some(type_of) = Type::from_token(&type_token) else {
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
            let arguments = if !args_and_types.is_empty() {
                Some(args_and_types)
            } else {
                None
            };
            return Ok(Statement::Fn {
                then_do: Box::new(Statement::Block(parse_statements(tokens, true)?)),
                identifier,
                arguments,
                return_type,
            });
        }
        _ => {
            return ParseError::from_token(&token, ExpectedEqualSignOrOpenParenOrOpenSq);
        }
    }
}

fn parse_expr(
    expr_tokens: &mut Peekable<IntoIter<Token>>,
    min_bp: u8,
) -> Result<Expression, ParseError> {
    let error = ParseError::from_token(
        expr_tokens.peek().expect("EOF got through type check"),
        UnexpectedTokenInExpression,
    );
    let mut left: Expression = match expr_tokens.next() {
        Some(t) => match t.get_token_type_consume() {
            TokenType::Exclamationmark => Expression::Unary {
                op: UnaryOp::Not,
                expression: Box::new(parse_expr(expr_tokens, 7)?),
            },
            TokenType::Minus => Expression::Unary {
                op: UnaryOp::Neg,
                expression: Box::new(parse_expr(expr_tokens, 7)?),
            },
            TokenType::OpenParen => {
                let e = parse_expr(expr_tokens, 0)?;
                let t = expr_tokens.next().expect("EOF got through type check");
                if t.get_token_type() != &TokenType::CloseParen {
                    return ParseError::from_token(&t, ExpectedCloseParenInExpr);
                }
                e
            }
            TokenType::Number(n) => Expression::Number(n),
            TokenType::Decimal(d) => Expression::Decimal(d),
            TokenType::Bool(b) => Expression::Bool(b),
            TokenType::Identifier(x) => Expression::Identifier(x),
            _ => return error,
        },
        None => unreachable!(),
    };
    loop {
        match expr_tokens.peek() {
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
                expr_tokens.next();
                let right = parse_expr(expr_tokens, bind.0)?;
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
    tokens: &mut Peekable<IntoIter<Token>>,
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
    token_type: TokenType,
}
impl ParseError {
    fn from_token<T>(token: &Token, error: ParseErrorType) -> Result<T, Self> {
        Err(ParseError {
            type_of: error,
            line_number: token.get_line(),
            token_type: token.clone().get_token_type_consume(),
        })
    }
}
impl Display for ParseError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtRslt {
        write!(
            f,
            "Error: {} in line {}, found token type: '{}'",
            self.type_of, self.line_number, self.token_type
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
    UnexpectedTokenInExpression,
    InvalidTypeAnnotation,
    CouldNotInferTypeOfDeclaredVar,
    UnexpectedToken,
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
            UnexpectedToken => "Unexpected token in stream",
        };
        write!(f, "{}", s)
    }
}

#[derive(Debug)]
pub enum Statement {
    Declare {
        identifier: String,
        value: Expression,
        type_of: Type,
    },
    Reassign {
        identifier: String,
        value: Expression,
    },
    Expression(Expression),
    Block(Vec<Statement>),
    If {
        condition: Expression,
        then_do: Vec<Statement>,
        else_do: Option<Box<Statement>>,
    },
    While {
        condition: Expression,
        then_do: Box<Statement>,
    },
    Fn {
        identifier: String,
        arguments: Option<Vec<(String, Type)>>,
        return_type: Option<Type>,
        then_do: Box<Statement>,
    },
    FnCall {
        identifier: String,
        arguments: Vec<(String, Type)>,
    },
    Return(Option<Expression>),
}

#[derive(Debug)]
pub enum Type {
    Num,
    Dec,
    Bol,
}
impl Type {
    fn from_token(token: &Token) -> Option<Type> {
        match token.get_token_type() {
            TokenType::NumType => Some(Type::Num),
            TokenType::DecType => Some(Type::Dec),
            TokenType::BolType => Some(Type::Bol),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub enum Expression {
    Number(i64),
    Decimal(f64),
    Bool(bool),
    Identifier(String),
    Unary {
        op: UnaryOp,
        expression: Box<Expression>,
    }, // Unary meaning one expression being operated on
    Binary {
        op: BinaryOp,
        expression0: Box<Expression>,
        expression1: Box<Expression>,
    }, // Binary meaning two expressions
}

#[derive(Debug)]
pub enum UnaryOp {
    Neg,
    Not,
}

#[derive(Debug)]
pub enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    Eq,
    NotEq,
    Less,
    Greater,
    LessEq,
    GreaterEq,
    And,
    Or,
}
