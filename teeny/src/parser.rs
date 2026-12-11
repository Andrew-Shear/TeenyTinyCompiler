use crate::lexer::*;
use crate::ast::ASTNode;

pub struct Parser {
    lex: Lexer,
    curr_token: Token,
    labels: Vec<String>
}

impl Parser {
    pub fn create(file: Vec<char>) -> Parser {
        let lex = Lexer::create(file);
        Parser{lex, curr_token: Token::EOF, labels: vec![]}
    }
}
