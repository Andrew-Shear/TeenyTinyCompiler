use crate::lexer::*;
use crate::ast::{ASTNode, AST, ASTType, Variable, Scope};
use std::collections::HashSet;

pub struct Parser<'a> {
    pub lex: Lexer<'a>,
    pub curr_token: Token<'a>,
    next_token: Token<'a>,
    labels_declared: HashSet<String>,
    labels_gotoed: Vec<String>
}

impl<'a> Parser<'a> {
    pub fn create(file: &'a [char]) -> Self {
        let lex = Lexer::create(file);
        let mut p = Parser{
            lex,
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

    pub fn program(&mut self) -> AST<'a> {
        let mut global_variables: Vec<Variable> = Vec::new();
        let mut statements: Vec<ASTNode> = Vec::new();
        let mut scopes: Vec<Scope> = Vec::new();
        let mut labels: Vec<String> = Vec::new();

        while self.curr_token == Token::NEWLINE {
            self.next_token();
        }

        while !self.is_at_end() {
            statements.push(self.statement());
        }

        for label in &self.labels_gotoed {
            if !self.labels_declared.contains(label) {
                self.abort("Attempted to GOTO an undeclared label.");
            }
        }

        AST::create(global_variables, statements, scopes, labels)
    }

    fn is_at_end(&self) -> bool {
        self.curr_token == Token::EOF
    }

    fn statement(&mut self) -> ASTNode<'a> {
        let statement: ASTNode = match self.curr_token {
            Token::PRINT => self.print_s(),
            Token::IF => self.if_s(),
            Token::WHILE => self.while_s(),
            Token::FOR => self.for_s(),
            Token::LABEL => self.label_s(),
            Token::GOTO => self.goto_s(),
            Token::LET => self.let_s(),
            Token::INPUT => self.input_s(),
            Token::FUNCTION => self.function_s(),
            _ => self.abort("Invalid statement.")
        };

        statement
    }

    fn while_s(&mut self) -> ASTNode<'a> {
        self.nl();
        todo!();
    }

    fn for_s(&mut self) -> ASTNode<'a> {
        self.nl();
        todo!();
    }

    fn label_s(&mut self) -> ASTNode<'a> {
        self.nl();
        todo!();
    }

    fn input_s(&mut self) -> ASTNode<'a> {
        self.nl();
        todo!();
    }

    fn let_s(&mut self) -> ASTNode<'a> {
        self.nl();
        todo!();
    }

    fn goto_s(&mut self) -> ASTNode<'a> {
        self.nl();
        todo!();
    }

    fn create_ast_node(&mut self, t: ASTType) -> ASTNode<'a> {
         ASTNode::create(std::mem::take(&mut self.curr_token), self.lex.line_number, t)
    }

    fn if_s(&mut self) -> ASTNode<'a> {
        let mut statement = self.create_ast_node(ASTType::STATEMENT);
        self.next_token();
        statement.add(self.comparison());

        self.match_t(&Token::THEN);
        self.nl();

        while self.curr_token != Token::ENDIF && self.curr_token != Token::ELSEIF && self.curr_token != Token::ELSE {
            statement.add(self.statement());
        }

        while self.curr_token == Token::ELSEIF {
            let mut current = self.create_ast_node(ASTType::STATEMENT);
            current.add(self.comparison());
            
            self.next_token();

            self.match_t(&Token::THEN);
            self.nl();

            while self.curr_token != Token::ENDIF && self.curr_token != Token::ELSEIF && self.curr_token != Token::ELSE {
                current.add(self.statement());
            }

            statement.add(current);
        }

        if self.curr_token == Token::ELSE {
            let mut current = self.create_ast_node(ASTType::STATEMENT);

            self.next_token();
            self.nl();
            while self.curr_token != Token::ENDIF {
                current.add(self.statement());
            }

            statement.add(current);
        }

        self.nl();
        statement
    }

    fn print_s(&mut self) -> ASTNode<'a> {
        let mut statement = self.create_ast_node(ASTType::STATEMENT);
        self.next_token();
        statement.add(self.comparison());
        self.nl();
        statement
    }

    fn function_s(&mut self) -> ASTNode<'a> {
        self.nl();
        todo!();
    }

    fn comparison(&mut self) -> ASTNode<'a> {
        self.nl();
        todo!();
    }

    fn nl(&mut self) {
        self.match_t(&Token::NEWLINE);
        while self.curr_token == Token::NEWLINE {
            self.next_token();
        }
    }
}
