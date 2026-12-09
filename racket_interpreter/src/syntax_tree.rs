use std::collections::HashMap;
use std::iter::Peekable;
use std::vec::IntoIter;

/// Syntax tree of SyntaxNodes and a collection of recorded variables.
#[derive(Debug)]
pub struct SyntaxTree {
    variables: HashMap<String, String>,
    root: SyntaxNode,
}

/*
 KEY

(+ 8 (multiply 2 3))
Atoms: "+" "8" "multiply" "2" "3"
What the list type in this class is, is something to store all elements in the ().
*/

/// A SyntaxNode is a node in the syntax tree.
/// # Examples
/// If we were to have (* 10 (+ 2 1))
///
/// Then Atom("*"), Atom("10"), List( Atom("+") Atom("2") Atom("1") )
#[derive(Debug)]
pub enum SyntaxNode {
    // Reminder, an atom is something like "Hello", 67, or 10.9.
    Atom(String),
    List(Vec<SyntaxNode>),
    Empty,
}

impl PartialEq for SyntaxNode {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Atom(l0), Self::Atom(r0)) => l0 == r0,
            (Self::List(l0), Self::List(r0)) => l0 == r0,
            _ => core::mem::discriminant(self) == core::mem::discriminant(other),
        }
    }
}

impl SyntaxTree {
    /// Create a new **SyntaxTree**.
    /// Must have a token stream which is already trimmed.
    ///
    /// For example, tokens for the expression `(* 10 (+ 2 1))` must be
    /// `["(", "*", "10", "(", "2", "1", ")", ")"]`
    pub fn new(token_stream: Vec<String>) -> Result<Self, String> {
        // https://doc.rust-lang.org/std/iter/struct.Peekable.html
        let mut tokens = token_stream.into_iter().peekable();
        match Self::parse(&mut tokens) {
            Ok(node) => Ok(Self {
                variables: HashMap::new(),
                root: node,
            }),
            Err(error) => Err(error),
        }
    }

    pub fn get_root(&self) -> &SyntaxNode {
        &self.root
    }

    /// Parse method, to be used upon making a new tree.
    /// Must use an iterator of Strings that must be peekable so the iterator doesn't get consumed just to make checks.
    fn parse(tokens: &mut Peekable<IntoIter<String>>) -> Result<SyntaxNode, String> {
        match tokens.next() {
            Some(token) if token == "(" => {
                let mut children = Vec::new();

                // We want to keep parsing until we find the terminating parens.
                while let Some(peek) = tokens.peek() {
                    if peek == ")" {
                        tokens.next();
                        return Ok(SyntaxNode::List(children));
                    }
                    children.push(Self::parse(tokens)?);
                }

                Err(String::from(
                    "Unexpected end of file: missing closing parenthesis",
                ))
            }
            Some(token) if token == ")" => Err(String::from("Unexpected token: ')'")),
            Some(token) => Ok(SyntaxNode::Atom(token)),
            None => Ok(SyntaxNode::Empty),
        }
    }
}

#[cfg(test)]
mod syntax_tree_tests {
    use super::*;

    fn create_test_tree(token_stream: &[&str]) -> SyntaxTree {
        SyntaxTree::new(tokenstream_from(token_stream)).unwrap()
    }

    fn tokenstream_from(token_stream: &[&str]) -> Vec<String> {
        token_stream
            .into_iter()
            .map(|string| String::from(*string))
            .collect()
    }

    #[test]
    fn build_empty_tree() {
        let test_tree = SyntaxTree::new(vec![]);
        match test_tree {
            Ok(node) => assert_eq!(*node.get_root(), SyntaxNode::Empty),
            Err(_) => assert!(false),
        }
    }

    #[test]
    fn empty_token_stream_makes_empty_tree() {
        assert_eq!(*create_test_tree(&[]).get_root(), SyntaxNode::Empty,);
    }

    #[test]
    fn test_single_atom() {
        assert_eq!(
            *create_test_tree(&["12"]).get_root(),
            SyntaxNode::Atom("12".to_string())
        );
    }

    #[test]
    fn test_simple_expression() {
        let test_tree = create_test_tree(&["(", "+", "2", "3", ")"]);

        assert_eq!(
            *test_tree.get_root(),
            SyntaxNode::List(vec![
                SyntaxNode::Atom("+".to_string()),
                SyntaxNode::Atom("2".to_string()),
                SyntaxNode::Atom("3".to_string()),
            ])
        );
    }

    #[test]
    fn test_nested_expression() {
        let test_tree = create_test_tree(&["(", "+", "(", "subtract", "5", "1", ")", "9", ")"]);

        assert_eq!(
            *test_tree.get_root(),
            SyntaxNode::List(vec![
                SyntaxNode::Atom("+".to_string()),
                SyntaxNode::List(vec![
                    SyntaxNode::Atom("subtract".to_string()),
                    SyntaxNode::Atom("5".to_string()),
                    SyntaxNode::Atom("1".to_string()),
                ]),
                SyntaxNode::Atom("9".to_string()),
            ])
        )
    }
}
