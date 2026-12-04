mod ast;
mod lexer;
mod parser;
mod tokens;

fn main() {
    let tokens = "x /= 10 + 31 * f(1);".into();
    let tokens = lexer::lex_code(tokens);
    let print_tokens = false;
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
