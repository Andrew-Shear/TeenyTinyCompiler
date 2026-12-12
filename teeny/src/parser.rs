use crate::lexer::*;
use crate::ast::*;
use std::collections::HashSet;

pub struct Parser {
    lex: Lexer,
    ast: AST,
    curr_token: Token,
    next_token: Token,
    labels_declared: HashSet<String>,
    labels_gotoed: Vec<String>
}

impl Parser {
    pub fn create(file: Vec<char>) -> Parser {
        let lex = Lexer::create(file);
        let ast = AST::create();
        let mut p = Parser{
            lex,
            ast,
            next_token: Token::EOF,
            curr_token: Token::EOF,
            labels_declared: HashSet::new(),
            labels_gotoed: vec![]
        };
        p.next_token();
        p.next_token();
        p
    }

    fn abort(&self, message: &str) -> ! {
        println!("ERROR AT LINE #{}:", self.lex.line_number);
        println!("{message}");
        panic!();
    }

    fn next_token(&mut self) {
        let t = std::mem::take(&mut self.next_token);
        self.next_token = self.lex.get_token();
        self.curr_token = t;
    }

    pub fn match_t(&self, t: &Token) {
        if *t != self.curr_token {
            self.abort("Syntax error.");
        }
    }

    pub fn program(&mut self) {
        while self.curr_token == Token::NEWLINE {
            self.next_token();
        }

        while self.curr_token != Token::EOF {
            let statement = self.statement();
            self.ast.add(statement);
        }

        for label in &self.labels_gotoed {
            if !self.labels_declared.contains(label) {
                self.abort("Attempted to GOTO an undeclared label.");
            }
        }
    }

    // TODO
    fn statement(&mut self) -> ASTNode {

        let Token::KEYWORD(keyword) = &self.curr_token else {
            self.abort("Statement expected.");
        };
        
        let statement: ASTNode = match keyword {
            Keyword::PRINT => self.print_s(),
            Keyword::IF => self.if_s(),
            Keyword::WHILE => self.while_s(),
            Keyword::FOR => self.for_s(),
            Keyword::LABEL => self.label_s(),
            Keyword::GOTO => self.goto_s(),
            Keyword::LET => self.let_s(),
            Keyword::INPUT => self.input_s(),
            Keyword::FUNCTION => self.function_s(),
            _ => self.abort("Invalid statement.")
        };

        self.nl();
        statement
    }

    fn while_s(&mut self) -> ASTNode {
        todo!();
    }

    fn for_s(&mut self) -> ASTNode {
        todo!();
    }

    fn label_s(&mut self) -> ASTNode {
        todo!();
    }

    fn input_s(&mut self) -> ASTNode {
        todo!();
    }

    fn let_s(&mut self) -> ASTNode {
        todo!();
    }

    fn goto_s(&mut self) -> ASTNode {
        todo!();
    }

    fn if_s(&mut self) -> ASTNode {
        todo!();
    }

    fn print_s(&mut self) -> ASTNode {
        todo!();
    }

    fn function_s(&mut self) -> ASTNode {
        todo!();
    }

    // nl ::= '\n'+
    fn nl(&mut self) {
        self.match_t(&Token::NEWLINE);
        while self.curr_token == Token::NEWLINE {
            self.next_token();
        }
    }
}
