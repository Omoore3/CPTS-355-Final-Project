use crate::Evaluation;

/// (+ arg1 arg2 ... argz)
/// (add arg1 arg2 ... argz)
pub fn add(args: &[String]) -> Evaluation {
    todo!()
}

/// (- arg1 arg2 ... argz)
/// (subtract arg1 arg2 ... argz)
pub fn subtract(args: &[String]) -> Evaluation {
    todo!()
}

/// (* arg1 arg2 ... argz)
/// (multiply arg1 arg2 ... argz)
pub fn multiply(args: &[String]) -> Evaluation {
    todo!()
}

/// (/ arg1 arg2 ... argz)
/// (divide arg1 arg2 ... argz)
pub fn divide(args: &[String]) -> Evaluation {
    todo!()
}

/// (modulo arg1 arg2 ... argz)
pub fn modulo(args: &[String]) -> Evaluation {
    todo!()
}

// ... add more

#[cfg(test)]
mod std_functions_tests {
    use super::*;
}
