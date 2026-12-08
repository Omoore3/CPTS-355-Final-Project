use std::collections::BTreeMap;
use std::collections::HashMap;

pub struct SyntaxTree {
    variables: HashMap<String, String>,
    root: SyntaxNode,
}

enum SyntaxNode {
    Token(String),
    Empty,
}

impl SyntaxTree {
    pub fn new(token_stream: Vec<String>) -> Self {
        Self {
            variables: HashMap::new(),
            root: SyntaxNode::Empty,
        }
    }

    fn parse(&self) {}
}

impl SyntaxNode {}
