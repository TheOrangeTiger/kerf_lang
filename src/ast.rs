use crate::tokens::{Token, TokenType};

pub trait IntoStatement {
    fn into_statement(self) -> Statement;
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

impl IntoStatement for Statement {
    fn into_statement(self) -> Statement {
        self
    }
}

#[derive(Debug, PartialEq)]
pub enum Type {
    Num,
    Dec,
    Bol,
}
impl Type {
    pub fn from_token(token: &Token, accept_numbers: bool) -> Option<Type> {
        match token.get_token_type() {
            TokenType::NumType => Some(Type::Num),
            TokenType::DecType => Some(Type::Dec),
            TokenType::BolType => Some(Type::Bol),
            TokenType::IsEqualTo
            | TokenType::IsNotEqualTo
            | TokenType::IsGreaterThan
            | TokenType::IsLessThan
            | TokenType::IsGreaterThanOrEqualTo
            | TokenType::IsLessThanOrEqualTo
            | TokenType::And
            | TokenType::Or
            | TokenType::Exclamationmark
                if accept_numbers =>
            {
                Some(Type::Bol)
            }
            TokenType::Number(_) if accept_numbers => Some(Type::Num),
            TokenType::Decimal(_) if accept_numbers => Some(Type::Dec),
            TokenType::Bool(_) if accept_numbers => Some(Type::Bol),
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
    FnCall {
        identifier: String,
        arguments: Vec<Expression>,
    },
}

impl IntoStatement for Expression {
    fn into_statement(self) -> Statement {
        Statement::Expression(self)
    }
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
