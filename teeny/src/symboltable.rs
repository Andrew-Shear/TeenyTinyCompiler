// TODO write tests
use std::collections::HashMap;
use crate::ast::ASTType;

pub struct SymbolTable<'a> {
    parent: Option<&'a SymbolTable<'a>>,
    table: HashMap<&'a[char], ASTType>
}

impl<'a> SymbolTable<'a> {
    pub fn create(parent: Option<&'a SymbolTable<'a>>) -> Self {
        SymbolTable {
            parent,
            table: HashMap::new()
        }
    }

    pub fn insert(&mut self, key: &'a[char], value: ASTType) {
        self.table.insert(key, value);
    }

    pub fn contains(&self, key: &'a[char]) -> bool {
        if self.table.contains_key(key) {
            return true;
        }

        if let Some(p) = self.parent {
            p.contains(key)
        } else {
            false
        }

    }

    pub fn get(&self, key: &'a[char]) -> Option<&ASTType> {
        if self.table.contains_key(key) {
            return self.table.get(key);
        }

        self.parent?.get(key)
    }
}
