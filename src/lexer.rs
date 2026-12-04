use crate::tokens::{Token, TokenStream, TokenType};
use std::fmt::{Display, Formatter, Result as FmtRslt};

pub fn lex_code(code: String) -> Result<TokenStream, Vec<LexError>> {
    let mut line_number = 1u64;
    let mut char_number = 1u64;
    let mut code = code.chars().peekable();
    let mut tokens = vec![];
    let mut errors = vec![];
    'big_loop: loop {
        char_number += 1;
        match code.next() {
            Some('\n') => {
                line_number += 1;
                char_number = 1;
            }
            Some(' ' | '\t' | '\r') => (),
            Some('>') => match code.peek() {
                Some('=') => {
                    code.next();
                    char_number += 1;
                    tokens.push(Token::new(
                        TokenType::IsGreaterThanOrEqualTo,
                        line_number,
                        char_number,
                    ));
                }
                _ => tokens.push(Token::new(
                    TokenType::IsGreaterThan,
                    line_number,
                    char_number,
                )),
            },
            Some('<') => match code.peek() {
                Some('=') => {
                    code.next();
                    char_number += 1;
                    tokens.push(Token::new(
                        TokenType::IsLessThanOrEqualTo,
                        line_number,
                        char_number,
                    ));
                }
                _ => tokens.push(Token::new(TokenType::IsLessThan, line_number, char_number)),
            },
            Some('=') => match code.peek() {
                Some('=') => {
                    code.next();
                    char_number += 1;
                    tokens.push(Token::new(TokenType::IsEqualTo, line_number, char_number));
                }
                _ => tokens.push(Token::new(TokenType::Equals, line_number, char_number)),
            },
            Some('!') => match code.peek() {
                Some('=') => {
                    code.next();
                    char_number += 1;
                    tokens.push(Token::new(
                        TokenType::IsNotEqualTo,
                        line_number,
                        char_number,
                    ));
                }
                _ => tokens.push(Token::new(
                    TokenType::Exclamationmark,
                    line_number,
                    char_number,
                )),
            },
            Some('+') => match code.peek() {
                Some('=') => {
                    code.next();
                    char_number += 1;
                    tokens.push(Token::new(TokenType::PlusEqual, line_number, char_number));
                }
                _ => tokens.push(Token::new(TokenType::Plus, line_number, char_number)),
            },
            Some('-') => match code.peek() {
                Some('=') => {
                    code.next();
                    char_number += 1;
                    tokens.push(Token::new(TokenType::MinusEqual, line_number, char_number));
                }
                _ => tokens.push(Token::new(TokenType::Minus, line_number, char_number)),
            },
            Some('*') => match code.peek() {
                Some('=') => {
                    code.next();
                    char_number += 1;
                    tokens.push(Token::new(
                        TokenType::MultiplyEqual,
                        line_number,
                        char_number,
                    ));
                }
                _ => tokens.push(Token::new(TokenType::Multiply, line_number, char_number)),
            },
            Some('%') => match code.peek() {
                Some('=') => {
                    code.next();
                    char_number += 1;
                    tokens.push(Token::new(TokenType::ModuloEqual, line_number, char_number));
                }
                _ => tokens.push(Token::new(TokenType::Modulo, line_number, char_number)),
            },
            Some('/') => match code.peek() {
                Some('/') => {
                    while code.peek().unwrap_or(&'\n') != &'\n' {
                        code.next();
                    }
                }
                Some('=') => {
                    code.next();
                    char_number += 1;
                    tokens.push(Token::new(TokenType::DivideEqual, line_number, char_number));
                }
                _ => tokens.push(Token::new(TokenType::Divide, line_number, char_number)),
            },
            Some('&') => match code.peek() {
                Some('&') => {
                    code.next();
                    char_number += 1;
                    tokens.push(Token::new(TokenType::And, line_number, char_number));
                }
                _ => errors.push(LexError::InvalidToken(
                    "&".to_string(),
                    line_number,
                    char_number,
                )),
            },
            Some('|') => match code.peek() {
                Some('|') => {
                    code.next();
                    char_number += 1;
                    tokens.push(Token::new(TokenType::Or, line_number, char_number));
                }
                _ => errors.push(LexError::InvalidToken(
                    "|".to_string(),
                    line_number,
                    char_number,
                )),
            },
            Some('(') => tokens.push(Token::new(TokenType::OpenParen, line_number, char_number)),
            Some(')') => tokens.push(Token::new(TokenType::CloseParen, line_number, char_number)),
            Some('{') => tokens.push(Token::new(TokenType::OpenBrace, line_number, char_number)),
            Some('}') => tokens.push(Token::new(TokenType::CloseBrace, line_number, char_number)),
            Some('[') => tokens.push(Token::new(TokenType::OpenSq, line_number, char_number)),
            Some(']') => tokens.push(Token::new(TokenType::CloseSq, line_number, char_number)),
            Some(';') => tokens.push(Token::new(TokenType::Semicolon, line_number, char_number)),
            Some(',') => tokens.push(Token::new(TokenType::Comma, line_number, char_number)),
            Some('?') => tokens.push(Token::new(
                TokenType::Questionmark,
                line_number,
                char_number,
            )),
            Some('.') => {
                let mut number = "0.".to_string();
                let mut allow = false;
                while code.peek().is_some_and(|c| c.is_ascii_digit()) {
                    if let Some(c_sanitized) = code.next() {
                        char_number += 1;
                        number.push(c_sanitized);
                        allow = true;
                    } else {
                        break;
                    }
                }
                if !allow {
                    errors.push(LexError::InvalidNumber(number, line_number, char_number));
                    continue 'big_loop;
                }
                if code
                    .peek()
                    .is_some_and(|c| c.is_ascii_alphabetic() || c == &'_')
                {
                    errors.push(LexError::InvalidNumber(number, line_number, char_number));
                    continue 'big_loop;
                }
                if let Ok(dec) = number.parse::<f64>() {
                    tokens.push(Token::new(
                        TokenType::Decimal(dec),
                        line_number,
                        char_number,
                    ));
                } else {
                    errors.push(LexError::InvalidNumber(number, line_number, char_number));
                }
            }
            Some(x) if x.is_ascii_digit() => {
                let mut number = x.to_string();
                while code.peek().is_some_and(|c| c.is_ascii_digit() || c == &'.') {
                    if let Some(c_sanitized) = code.next() {
                        char_number += 1;
                        number.push(c_sanitized);
                    } else {
                        break;
                    }
                }
                if code
                    .peek()
                    .is_some_and(|c| c.is_ascii_alphabetic() || c == &'_')
                {
                    errors.push(LexError::InvalidNumber(number, line_number, char_number));
                    continue 'big_loop;
                }
                if number.contains('.') {
                    if let Ok(dec) = number.parse::<f64>() {
                        tokens.push(Token::new(
                            TokenType::Decimal(dec),
                            line_number,
                            char_number,
                        ));
                    } else {
                        errors.push(LexError::InvalidNumber(number, line_number, char_number));
                    }
                } else {
                    if let Ok(int) = number.parse::<i64>() {
                        tokens.push(Token::new(TokenType::Number(int), line_number, char_number));
                    } else {
                        errors.push(LexError::InvalidNumber(number, line_number, char_number));
                    }
                }
            }
            Some(x) if x.is_ascii_alphabetic() || x == '_' => {
                let mut word = x.to_string();
                while code
                    .peek()
                    .is_some_and(|c| c.is_ascii_alphanumeric() || c == &'_')
                {
                    if let Some(c_sanitized) = code.next() {
                        char_number += 1;
                        word.push(c_sanitized);
                    } else {
                        break;
                    }
                }
                match TokenType::from_word(word) {
                    Ok(tok) => tokens.push(Token::new(tok, line_number, char_number)),
                    Err(word) => {
                        errors.push(LexError::InvalidIdentifier(word, line_number, char_number))
                    }
                }
            }
            Some(x) => errors.push(LexError::InvalidToken(x.into(), line_number, char_number)),
            None => {
                tokens.push(Token::new(TokenType::Eof, line_number, char_number));
                break;
            }
        }
    }
    if errors.is_empty() {
        return Ok(TokenStream::from_vec(tokens));
    }
    Err(errors)
}

#[derive(Debug, PartialEq)]
pub enum LexError {
    InvalidToken(String, u64, u64),
    InvalidNumber(String, u64, u64),
    InvalidIdentifier(String, u64, u64),
}

impl Display for LexError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtRslt {
        match self {
            Self::InvalidToken(s, l, c) => {
                write!(f, "Lex Error: Invalid Token {} in line {}:{}", s, l, c)
            }
            Self::InvalidNumber(s, l, c) => {
                write!(f, "Lex Error: Invalid Number {} in line {}:{}", s, l, c)
            }
            Self::InvalidIdentifier(s, l, c) => {
                write!(f, "Lex Error: Invalid Identifier {} in line {}:{}", s, l, c)
            }
        }
    }
}
