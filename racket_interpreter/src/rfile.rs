use std::io::Write;
use std::{
    fs::File,
    io::{self, BufRead, BufReader},
};

use crate::syntax_tree::SyntaxTree;
use crate::evaluator::Evaluator;
use std::ffi::OsString;
/// Takes an argument for a windows compatible file path and passes to
/// syntax tree / evaluator.
pub fn run_file(file_path: &OsString) -> Result<(), Box<dyn std::error::Error>> {
    let mut input = String::new();
    let mut tokens: Vec<String>;
    let mut evaluator = Evaluator::new();

    let file = File::open(file_path)?;
    let reader = BufReader::new(file);
    
    let mut lines = reader.lines();

    while let Some(line) = lines.next(){
        input.clear();

        //print!("Rustket> ");
        // let _ = io::stdout().flush().unwrap();
        input = line?;
        
        let mut opn_ct = 0;
        let mut cls_ct = 0;
        let mut app_input = String::new();

        for ch in input.chars(){
            if ch == '('{
                opn_ct += 1;
            }
            if ch == ')'{
                cls_ct += 1;
            }
        }
        while opn_ct != cls_ct{
            //print!("...\t");
            //let _ = io::stdout().flush().unwrap();
            app_input = match lines.next(){
                Some(result) => result?,
                None => break, //
            };
            input.push_str(&app_input);
            
            opn_ct = 0;
            cls_ct = 0;
            for ch in input.chars(){
                if ch == '('{
                    opn_ct += 1;
                }
                if ch == ')'{
                    cls_ct += 1;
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
            Ok(tree) => match evaluator.evaluate(&tree){
                Ok(value) => if value == ""{
                    ()
                } else {
                    println!("{value}")
                },
                Err(error) => eprintln!("{error}"),
            },
            Err(error) => eprintln!("{error}"),
        }
    }
    Ok(())

}
