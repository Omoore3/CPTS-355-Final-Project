use std::io;
use std::io::Write;

use crate::evaluator::Evaluator;
use crate::syntax_tree::SyntaxTree;

/// Start the user interface (repl) that will prompt the user to begin coding.
pub fn start_repl() {
    // Create the CLI that will be used to make a scheme repl.
    let mut input = String::new();
    let mut tokens: Vec<String>;
    let mut evaluator = Evaluator::new();

    loop {
        input.clear();

        print!("Rustket> ");
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut input).unwrap();

        let mut open_count = 0;
        let mut close_count = 0;
        let mut app_input = String::new();

        for ch in input.chars() {
            if ch == '(' {
                open_count += 1;
            }
            if ch == ')' {
                close_count += 1;
            }
        }
        while open_count != close_count {
            print!("...\t");
            io::stdout().flush().unwrap();
            io::stdin().read_line(&mut app_input).unwrap();
            input.push_str(&app_input);

            open_count = 0;
            close_count = 0;
            for ch in input.chars() {
                if ch == '(' {
                    open_count += 1;
                }
                if ch == ')' {
                    close_count += 1;
                }
            }
            app_input.clear();
        }

        tokens = input.split_whitespace().map(str::to_owned).collect();

        let mut i = 0;
        while i < tokens.len() {
            if tokens[i].starts_with('(') && tokens[i].len() > 1 {
                let rest = tokens[i].split_off(1);
                tokens.insert(i + 1, rest);
            } else {
                i += 1;
            }
        }

        let mut i = 0;
        while i < tokens.len() {
            let len = tokens[i].len();

            if tokens[i].ends_with(')') && len > 1 {
                let closing = tokens[i].split_off(len - 1);
                tokens.insert(i + 1, closing);
            } else {
                i += 1;
            }
        }

        match SyntaxTree::new(tokens) {
            Ok(tree) => match evaluator.evaluate(&tree) {
                Ok(value) => {
                    if value == "" {
                        ()
                    } else {
                        println!("{value}")
                    }
                }
                Err(error) => eprintln!("{error}"),
            },
            Err(error) => eprintln!("{error}"),
        }
    }
}
