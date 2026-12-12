use crate::lexer::*;

pub enum ASTType {
    STATEMENT,
    INT,
    FLOAT,
    BOOL,
    STRING
}

pub struct ASTNode {
    token: Token,
    line_number: usize,
    children: Vec<ASTNode>,
    eval_type: ASTType
}

impl ASTNode {
    pub fn create(token: Token, line_number: usize, eval_type: ASTType) -> ASTNode {
        ASTNode {
            token,
            line_number,
            eval_type,
            children: Vec::new()
        }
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

pub struct AST {
    global_variables: Vec<Variable>,
    statements: Vec<ASTNode>,
    scopes: Vec<Scope>,
    labels: Vec<String>
}

impl AST {
    pub fn create() -> AST {
        AST {
            global_variables: Vec::new(),
            statements: Vec::new(),
            labels: Vec::new(),
            scopes: Vec::new()
        }
    }

    // TODO
    pub fn add(&self, node: ASTNode) {
    }
}
