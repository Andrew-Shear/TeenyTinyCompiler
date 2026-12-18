use crate::lexer::*;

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

pub struct Variable {
    name: String,
    eval_type: ASTType,
}

impl Variable {
    pub fn create(name: String, eval_type: ASTType) -> Variable {
        Variable { name, eval_type }
    }
}

pub struct Scope {
    name: String,
    variables: Vec<Variable>
}

impl Scope {
    pub fn create(name: String) -> Scope {
        Scope { name, variables: Vec::new() }
    }
}

pub struct AST<'a> {
    global_variables: Vec<Variable>,
    statements: Vec<ASTNode<'a>>,
    scopes: Vec<Scope>,
    labels: Vec<String>
}

impl<'a> AST<'a> {
    pub fn create(
        global_variables: Vec<Variable>,
        statements: Vec<ASTNode<'a>>,
        scopes: Vec<Scope>,
        labels: Vec<String>) -> Self {
        AST {
            global_variables,
            statements,
            labels,
            scopes
        }
    }

    pub fn add(&self, node: ASTNode) {
        todo!();
    }
}
