mod ast;
mod lexer;
mod parser;
mod tokens;

fn main() {
    let tokens = "?f() { 1 + } ?y = ; 5;".into();
    let tokens = lexer::lex_code(tokens);
    let print_tokens = true;
    let tokens = match tokens {
        Err(e) => {
            e.iter().for_each(|x| println!("{}", x));
            return;
        }
        Ok(o) => {
            if print_tokens {
                println!("{}", o);
            }
            o
        }
    };
    let parsed_declare = parser::parser(tokens);
    match parsed_declare {
        Err(e) => e.iter().for_each(|x| println!("{}", x)),
        Ok(o) => println!("{:#?}", o),
    }
}
