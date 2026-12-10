pub mod evaluator;
pub mod file_streamer;
pub mod rfile;
pub mod repl;
pub mod repl_streamer;
pub mod scheme_streamer;
pub mod std_functions;
pub mod syntax_tree;

type Evaluation = Result<String, String>;

type Function = fn(&[String]) -> Evaluation;
