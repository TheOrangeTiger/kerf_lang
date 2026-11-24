mod lexer;
mod parser;
mod tokens;

fn main() {
    let tokens = "?x = !10+36 == 284 - x;".into();
    let tokens = lexer::lex_code(tokens);
    let parsed_declare = parser::parser(tokens.unwrap());
    println!("{:#?}", parsed_declare);
}
