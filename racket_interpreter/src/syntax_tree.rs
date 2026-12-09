use std::collections::BTreeMap;
use std::iter::Peekable;
use std::vec::IntoIter;

/// Syntax tree of SyntaxNodes and a collection of recorded variables.
#[derive(Debug)]
pub struct SyntaxTree {
    variables: BTreeMap<String, String>,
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
enum SyntaxNode {
    // Reminder, an atom is something like "Hello", 67, or 10.9.
    Atom(String),
    List(Vec<SyntaxNode>),
    Empty,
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
                variables: BTreeMap::new(),
                root: node,
            }),
            Err(error) => Err(error),
        }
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

                panic!("Unexpected end of file: missing closing parenthesis");
            }
            Some(token) if token == ")" => {
                panic!("Unexpected token: ')'");
            }
            Some(token) => Ok(SyntaxNode::Atom(token)),
            None => Ok(SyntaxNode::Empty),
        }
    }
}

#[cfg(test)]
mod syntax_tree_tests {
    use super::*;

    // #[test]
    // fn build_empty_tree() ->
}
