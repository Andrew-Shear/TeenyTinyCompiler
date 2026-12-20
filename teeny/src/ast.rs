use crate::lexer::*;
use std::collections::HashMap;

#[derive(Clone,PartialEq)]
pub enum ASTType {
    STATEMENT,
    INT,
    FLOAT,
    BOOL,
    STRING
}

pub struct ASTNode<'a> {
    pub token: Token<'a>,
    line_number: usize,
    children: Vec<ASTNode<'a>>,
    eval_type: ASTType
}

impl<'a> ASTNode<'a> {
    pub fn create(token: Token<'a>, line_number: usize, eval_type: ASTType) -> ASTNode<'a> {
        let mut node = ASTNode {
            token: Token::EOF,
            line_number,
            eval_type,
            children: Vec::new()
        };
        node.token = token;
        node
    }

    pub fn add(&mut self, node: ASTNode<'a>) {
        self.children.push(node);
    }
}

pub struct Variable<'a> {
    pub eval_type: ASTType,
    pub scope: &'a[char]
}

impl<'a> Variable<'a> {
    pub fn create(eval_type: ASTType, scope: &'a[char]) -> Variable<'a> {
        Variable { eval_type, scope }
    }
}


pub struct AST<'a> {
    pub symbols: HashMap<&'a[char], Variable<'a>>,
    statements: Vec<ASTNode<'a>>,
    labels: Vec<String>
}

impl<'a> AST<'a> {
    pub fn create() -> Self {
        AST {
            statements: Vec::new(),
            labels: Vec::new(),
            symbols: HashMap::new()
        }
    }

    pub fn add(&mut self, node: ASTNode<'a>) {
        self.statements.push(node);
    }
    /*
    pub fn create(
        statements: Vec<ASTNode<'a>>,
        symbols: HashMap<&'a[char], Variable<'a>>,
        labels: Vec<String>) -> Self {
        AST {
            statements,
            labels,
            symbols
        }
    }*/
}
