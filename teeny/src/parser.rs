// write tests
use crate::lexer::*;
use crate::ast::{ASTNode, AST, ASTType, Variable};
use std::collections::HashSet;

pub struct Parser<'a> {
    pub lex: Lexer<'a>,
    pub curr_token: Token<'a>,
    next_token: Token<'a>,
    labels_declared: HashSet<String>,
    labels_gotoed: Vec<String>,
    ast: AST<'a>,
    scope: &'a[char],
    global_scope: &'a[char]
}

impl<'a> Parser<'a> {
    pub fn create(file: &'a [char], global_scope: &'a [char]) -> Self {
        let lex = Lexer::create(file);
        let mut p = Parser{
            lex,
            next_token: Token::EOF,
            curr_token: Token::EOF,
            labels_declared: HashSet::new(),
            labels_gotoed: Vec::new(),
            ast: AST::create(),
            global_scope,
            scope: global_scope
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

    pub fn match_t(&mut self, t: &Token) {
        if *t != self.curr_token {
            self.abort("Syntax error.");
        }
        self.next_token();
    }

    pub fn program(&mut self) {

        while self.curr_token == Token::NEWLINE {
            self.next_token();
        }

        while !self.is_at_end() {
            if self.curr_token == Token::FUNCTION {
                let f = self.function_s();
                self.ast.add(f);
            } else {
                let s = self.statement();
                self.ast.add(s);
            }
        }

        for label in &self.labels_gotoed {
            if !self.labels_declared.contains(label) {
                self.abort("Attempted to GOTO an undeclared label.");
            }
        }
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
        let mut statement = self.create_ast_node(ASTType::STATEMENT);
        statement.add(self.comparison());

        self.match_t(&Token::REPEAT);
        self.nl();
        while self.curr_token != Token::ENDWHILE {
            statement.add(self.statement());
        }

        self.nl();
        statement
    }

    fn for_s(&mut self) -> ASTNode<'a> {
        let mut statement = self.create_ast_node(ASTType::STATEMENT);
        let variable = self.variable();
        let variable = match variable {
            None => {
                // variable already exists
                let Token::IDENT(name) = self.curr_token else {
                    self.abort("Expected a variable in foor loop declaration.");
                };

                if !self.ast.symbols.contains_key(name) {
                    self.abort("Attemped to declare a new variable without declaring a type.");
                }
                 self.ast.symbols.get(name).unwrap().eval_type.clone()
            },
            Some(var) => {
                // new variable
                if var != ASTType::INT && var != ASTType::FLOAT {
                    self.abort("Attempted to create a for loop without an integer or float.");
                }

                let var_node = self.create_ast_node(var.clone());
                let Token::IDENT(name) = var_node.token else {
                    self.abort("Non-IDENT token found inside variable (??)");
                };

                if !self.ast.symbols.contains_key(name) {
                    // TODO: bug/feature here: variable names cannot be reused (stupid)
                    self.abort("Attempted to re-declare an existing variable.");
                }

                self.ast.symbols.insert(name, Variable::create(var.clone(), self.scope));
                statement.add(var_node);
                var
            }
        };

        let Token::IDENT(_) = self.curr_token else {
            self.abort("Expected a variable in foor loop declaration.");
        };

        self.create_ast_node(variable);
        self.match_t(&Token::EQ);
        statement.add(self.expression());
        self.match_t(&Token::TO);
        statement.add(self.expression());
        self.match_t(&Token::REPEAT);
        self.nl();

        while self.curr_token != Token::ENDFOR {
            statement.add(self.statement());
        }

        self.match_t(&Token::ENDFOR);

        self.nl();
        statement
    }

    fn label_s(&mut self) -> ASTNode<'a> {
        self.nl();
        todo!();
    }

    fn input_s(&mut self) -> ASTNode<'a> {
        // needs optional variable
        self.nl();
        todo!();
    }

    fn let_s(&mut self) -> ASTNode<'a> {
        // needs optional variable
        self.nl();
        todo!();
    }

    fn goto_s(&mut self) -> ASTNode<'a> {
        self.nl();
        todo!();
    }

    fn create_ast_node(&mut self, t: ASTType) -> ASTNode<'a> {
         let node = ASTNode::create(std::mem::take(&mut self.curr_token), self.lex.line_number, t);
         self.next_token();
         node
    }

    fn if_s(&mut self) -> ASTNode<'a> {
        let mut statement = self.create_ast_node(ASTType::STATEMENT);
        statement.add(self.comparison());

        self.match_t(&Token::THEN);
        self.nl();

        while self.curr_token != Token::ENDIF && self.curr_token != Token::ELSEIF && self.curr_token != Token::ELSE {
            statement.add(self.statement());
        }

        while self.curr_token == Token::ELSEIF {
            let mut current = self.create_ast_node(ASTType::STATEMENT);
            current.add(self.comparison());

            self.match_t(&Token::THEN);
            self.nl();

            while self.curr_token != Token::ENDIF && self.curr_token != Token::ELSEIF && self.curr_token != Token::ELSE {
                current.add(self.statement());
            }

            statement.add(current);
        }

        if self.curr_token == Token::ELSE {
            let mut current = self.create_ast_node(ASTType::STATEMENT);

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
        statement.add(self.comparison());
        self.nl();
        statement
    }

    fn function_s(&mut self) -> ASTNode<'a> {
        // TODO: update scope as I parse through this
        self.nl();
        todo!();
    }

    fn expression(&mut self) -> ASTNode<'a> {
        todo!();
    }
    
    fn comparison(&mut self) -> ASTNode<'a> {
        todo!();
    }

    fn variable(&mut self) -> Option<ASTType> {
        todo!();
    }

    fn nl(&mut self) {
        self.match_t(&Token::NEWLINE);
        while self.curr_token == Token::NEWLINE {
            self.next_token();
        }
    }
}
