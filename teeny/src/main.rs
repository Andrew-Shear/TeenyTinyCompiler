use teeny::lexer::{Token, Lexer};
use std::fs;

fn main() {
    let file: Vec<char> = fs::read_to_string("test.teeny").expect("Unable to open code file. Does this executable have permission to read your code?").chars().collect();
    let mut lexer = Lexer::create(&file);
    let mut tok = lexer.get_token();
    while tok != Token::EOF {
        println!("Token is: {tok:?}");
        tok = lexer.get_token();
    }
}
