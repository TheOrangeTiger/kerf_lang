mod lexer;
mod parser;
mod tokens;

fn main() {
    let tokens = "?x(x[num], y[num]) [num] {
        ?x = 10
        }"
    .into();
    let tokens = lexer::lex_code(tokens).unwrap();
    tokens.iter().for_each(|x| println!("{}", x));
    let parsed_declare = parser::parser(tokens);
    if let Err(e) = parsed_declare {
        println!("{}", e);
    };
}
