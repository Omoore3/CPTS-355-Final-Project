use crate::Evaluation;

/// (+ arg1 arg2 ... argz)
/// (add arg1 arg2 ... argz)

///NOTE: When calling, exclude operands

pub fn add(args: &[String]) -> Evaluation {
    
    let mut sum: i64 = 0;
    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => return Err(format!("Could not parse String to i64 when adding. String: {}", arg)),
        };
        sum += n;
    }
    Ok(sum.to_string())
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

pub fn equal(args: &[String]) -> Evaluation {
    todo!()
}

pub fn less_than(args: &[String]) -> Evaluation {
    todo!()
}

pub fn less_than_or_equal(args: &[String]) {
    todo!()
}

pub fn greater_than(args: &[String]) -> Evaluation {
    todo!()
}

pub fn greater_than_or_equal(args: &[String]) -> Evaluation {
    todo!()
}

pub fn min(args: &[String]) -> Evaluation {
    todo!()
}

pub fn max(args: &[String]) -> Evaluation {
    todo!()
}

pub fn abs(args: &[String]) -> Evaluation {
    todo!()
}

pub fn cons(args: &[String]) -> Evaluation {
    todo!()
}

pub fn car(args: &[String]) -> Evaluation {
    todo!()
}

pub fn cdr(args: &[String]) -> Evaluation {
    todo!()
}

pub fn list(args: &[String]) -> Evaluation {
    todo!()
}

pub fn length(args: &[String]) -> Evaluation {
    todo!()
}

pub fn append(args: &[String]) -> Evaluation {
    todo!()
}

pub fn null(args: &[String]) -> Evaluation {
    todo!()
}

#[cfg(test)]
mod std_functions_tests {
    use super::*;
}
