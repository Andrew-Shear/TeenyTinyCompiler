use teeny::lexer::{Token, Lexer};

fn main() {
    let mut lexer = Lexer::create("test.teeny");
    let mut tok = lexer.get_token();
    while tok != Token::EOF {
        println!("Token is: {tok:?}");
        tok = lexer.get_token();
    }
}
