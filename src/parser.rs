use crate::parser::ParseErrorType::*;
use crate::tokens::{Token, TokenType};
use std::iter::Peekable;
use std::vec::IntoIter;

pub fn parser(tokens: Vec<Token>) -> Result<Vec<Statement>, ParseError> {
    let mut tokens = tokens.into_iter().peekable();
    // let mut errors = vec![];
    let mut statements = vec![];
    loop {
        let c = tokens.next().unwrap_or(Token::EOF).get_token_type_consume();
        match c {
            TokenType::Questionmark => {
                statements.push(parse_function_or_declare(&mut tokens)?);
            }
            TokenType::Eof => break,
            _ => break,
        }
    }
    Ok(statements)
}

fn parse_function_or_declare(
    tokens: &mut Peekable<IntoIter<Token>>,
) -> Result<Statement, ParseError> {
    let token = tokens.next().unwrap_or(Token::EOF);
    let line = token.get_line();
    let identifier = match token.get_token_type_consume() {
        TokenType::Identifier(x) => x,
        _ => return ParseError::from_line(line, ExpectedIdentifier),
    };
    let token = tokens.next().unwrap_or(Token::EOF);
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
                    return ParseError::from_token(&close_sq_check, ExpectedCloseSq);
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
                            _ => continue,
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
                    return ParseError::from_token(&token, ExpectedIdentifier);
                }
                let identifier = match token.get_token_type_consume() {
                    TokenType::Identifier(s) => s,
                    _ => unreachable!(),
                };
                let type_of = tokens
                    .next()
                    .expect("EOF got through identifier token check");
                let Some(type_of) = Type::from_token(&type_of) else {
                    return ParseError::from_token(&type_of, ExpectedTypeAnnotation);
                };
                args_and_types.push((identifier, type_of));
            }
            let token = tokens.next().expect("EOF got through type token check");
            let return_type = match token.get_token_type() {
                TokenType::OpenSq => {
                    let type_token = tokens.next().expect("EOF got through open sq token check");
                    let Some(type_of) = Type::from_token(&type_token) else {
                        return ParseError::from_token(&type_token, ExpectedTypeAnnotation);
                    };
                    let close_sq_check = tokens.next().expect("EOF got through type token check");
                    if close_sq_check.get_token_type() != &TokenType::CloseSq {
                        return ParseError::from_token(&close_sq_check, ExpectedCloseSq);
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
            let flag = args_and_types.is_empty();
            let mut args = Some(args_and_types);
            if flag {
                args = None;
            }
            return parse_function(tokens, return_type, identifier, args);
        }
        _ => {
            return ParseError::from_token(&token, ExpectedEqualSignOrOpenParenOrOpenBrace);
        }
    }
}

fn parse_expr(
    expr_tokens: &mut Peekable<IntoIter<Token>>,
    min_bp: u8,
) -> Result<Expression, ParseError> {
    let mut left: Expression = match expr_tokens.next() {
        Some(t) => {
            let line = t.get_line();
            match t.get_token_type_consume() {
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
                    let t = expr_tokens.next().unwrap_or(Token::EOF);
                    if t.get_token_type() != &TokenType::CloseParen {
                        return ParseError::from_token(&t, ExpectedCloseParen);
                    }
                    e
                }
                TokenType::Number(n) => Expression::Number(n),
                TokenType::Decimal(d) => Expression::Decimal(d),
                TokenType::Bool(b) => Expression::Bool(b),
                TokenType::Identifier(x) => Expression::Identifier(x),
                _ => return ParseError::from_line(line, UnexpectedTokenInExpression),
            }
        }
        None => panic!("EOF got through type check"),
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
    let mut expr = vec![];
    loop {
        let token = tokens
            .next()
            .expect("EOF got through semicolon token check");
        match token.get_token_type() {
            TokenType::Semicolon => break,
            TokenType::Eof => return ParseError::from_token(&token, ExpectedSemicolon),
            _ => (),
        }
        expr.push(token);
    }
    let value = parse_expr(&mut expr.into_iter().peekable(), 0)?;
    Ok(Statement::Declare {
        identifier,
        value,
        type_of,
    })
}

fn parse_function(
    tokens: &mut Peekable<IntoIter<Token>>,
    return_type: Option<Type>,
    identifier: String,
    arguments: Option<Vec<(String, Type)>>,
) -> Result<Statement, ParseError> {
    let mut body = vec![];
    let mut nest_level = 0;
    loop {
        let token = tokens
            .next()
            .expect("EOF got through semicolon token check");
        match token.get_token_type() {
            TokenType::CloseBrace => {
                if nest_level == 0 {
                    break;
                } else {
                    nest_level -= 1;
                }
            }
            TokenType::OpenBrace => nest_level += 1,
            TokenType::Eof => return ParseError::from_token(&token, ExpectedSemicolon),
            _ => (),
        }
        body.push(token);
    }
    todo!()
}

#[derive(Debug)]
pub struct ParseError {
    type_of: ParseErrorType,
    line_number: u64,
}
impl ParseError {
    fn from_token<T>(token: &Token, error: ParseErrorType) -> Result<T, Self> {
        Err(ParseError {
            type_of: error,
            line_number: token.get_line(),
        })
    }
    fn from_line<T>(line: u64, error: ParseErrorType) -> Result<T, Self> {
        Err(ParseError {
            type_of: error,
            line_number: line,
        })
    }
}

#[derive(Debug)]
pub enum ParseErrorType {
    ExpectedIdentifier,
    ExpectedTypeAnnotation,
    ExpectedEqualSignOrOpenParenOrOpenBrace,
    ExpectedOpenSqOrOpenBrace,
    ExpectedEqualSign,
    ExpectedCloseSq,
    ExpectedCloseParen,
    ExpectedOpenBrace,
    ExpectedValue,
    ExpectedExpression,
    ExpectedSemicolon,
    UnexpectedTokenInExpression,
    InvalidTypeAnnotation,
    CouldNotInferTypeOfDeclaredVar,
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
        arguments: Vec<(String, Type)>,
        return_type: Option<Type>,
        then_do: Box<Statement>,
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
