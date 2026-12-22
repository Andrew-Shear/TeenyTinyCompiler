use crate::lexer::*;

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




pub struct AST<'a> {
    statements: Vec<ASTNode<'a>>,
    labels: Vec<String>
}

impl<'a> AST<'a> {
    pub fn create() -> Self {
        AST {
            statements: Vec::new(),
            labels: Vec::new(),
        }
    }

    pub fn add(&mut self, node: ASTNode<'a>) {
        self.statements.push(node);
    }
}
