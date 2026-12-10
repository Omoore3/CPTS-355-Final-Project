use std::collections::HashMap;
use crate::{Evaluation, Function};

/// Returns a HashMap that maps Racket standard function names to their implementation.
/// For instance, "+" maps to std_functions::add.
/// When adding a new standard function, be sure to also add it to this list!
pub fn get_identifiers() -> HashMap<&'static str, Function> {
    let mut map: HashMap<&'static str, Function> = HashMap::new();
    map.insert("+", add);
    map.insert("-", subtract);
    map.insert("*", multiply);
    map.insert("/", divide);
    map.insert("modulo", modulo);
    map.insert("equal?", equal);
    map.insert("=", equal);
    map.insert("<", less_than);
    map.insert("<=", less_than_or_equal);
    map.insert(">", greater_than);
    map.insert(">=", greater_than_or_equal);
    map.insert("min", min);
    map.insert("max", max);
    map.insert("abs", abs);
    map
}

/// (+ arg1 arg2 ... argz)
/// (add arg1 arg2 ... argz)
///NOTE: When calling, exclude operands
pub fn add(args: &[String]) -> Evaluation {
    let mut sum: i64 = 0;

    if args.is_empty() {
        return Ok(sum.to_string());
    }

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
    let mut difference: i64 = 0;
    let mut difference_usable: bool = false;

    if args.is_empty() {
        return Err("Racket - function requires at least one argument.".to_string());
    }

    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => return Err(format!("Could not parse String to i64 when subtracting. String: {}", arg)),
        };
        if args.len() == 1 {
            difference = difference - n;
            break;
        }

        if difference_usable {
            difference -= n;
        }
        else {
            difference = n;
            difference_usable = true;
        }
    }
    Ok(difference.to_string())
}

/// (* arg1 arg2 ... argz)
/// (multiply arg1 arg2 ... argz)
pub fn multiply(args: &[String]) -> Evaluation {
    let mut product: i64 = 1;

    if args.is_empty() {
        return Ok(product.to_string());
    }

    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => return Err(format!("Could not parse String to i64 when multiplying. String: {}", arg)),
        };
        product *= n;
    }
    Ok(product.to_string())
}

/// (/ arg1 arg2 ... argz)
/// (divide arg1 arg2 ... argz)
pub fn divide(args: &[String]) -> Evaluation {
    let mut quotient: i64 = 0;

    if args.is_empty() {
        return Err("Racket / function requires at least one argument.".to_string());
    }

    let mut quotient_usable: bool = false;
    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => return Err(format!("Could not parse String to i64 when dividing. String: {}", arg)),
        };

        if n == 0 {
            return Err("Division by zero is not allowed.".to_string());
        }

        else if args.len() == 1 {
            quotient = 1 / n;
            break;
        }

        else if quotient_usable {
            quotient /= n;
        }
        else {
            quotient = n;
            quotient_usable = true;
        }
    }
    Ok(quotient.to_string())
}

/// (modulo arg1 arg2 ... argz)
pub fn modulo(args: &[String]) -> Evaluation {
    let mut remainder: i64 = 0;
    let mut remainder_usable: bool = false;

    if args.len() < 2 {
        return Err("Racket modulo function requires at least two arguments.".to_string());
    }

    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => return Err(format!("Could not parse String to i64 when calculating modulo. String: {}", arg)),
        };

        if n == 0 {
            return Err("Modulo by zero is not allowed.".to_string());
        }

        if remainder_usable {
            remainder %= n;
        }
        else {
            remainder = n;
            remainder_usable = true;
        }
    }
    Ok(remainder.to_string())
}

pub fn equal(args: &[String]) -> Evaluation {
    let mut prev: i64 = 0;
    let mut prev_usable: bool = false;

    if args.is_empty() {
        return Err("Racket = function requires at least one argument.".to_string());
    }

    if args.len() == 1 {
        return Ok("#t".to_string());
    }

    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => return Err(format!("Could not parse String to i64 when comparing = equality. String: {}", arg)),
        };
        if prev_usable {
            if prev != n {
                return Ok("#f".to_string());
            }
        }
        else {
            prev = n;
            prev_usable = true;
        }
    }
    Ok("#t".to_string())
}

pub fn less_than(args: &[String]) -> Evaluation {
    let mut prev: i64 = 0;
    let mut prev_usable: bool = false;

    if args.len() < 2 {
        return Err("Racket < function requires at least two arguments.".to_string());
    }

    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => return Err(format!("Could not parse String to i64 when comparing <. String: {}", arg)),
        };
        if prev_usable {
            if prev >= n {
                return Ok("#f".to_string());
            }
        }
        else {
            prev = n;
            prev_usable = true;
        }
    }
    Ok("#t".to_string())
}

pub fn less_than_or_equal(args: &[String]) -> Evaluation {
    let mut prev: i64 = 0;
    let mut prev_usable: bool = false;

    if args.len() < 2 {
        return Err("Racket <= function requires at least two arguments.".to_string());
    }

    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => return Err(format!("Could not parse String to i64 when comparing <=. String: {}", arg)),
        };
        if prev_usable {
            if prev > n {
                return Ok("#f".to_string());
            }
        }
        else {
            prev = n;
            prev_usable = true;
        }
    }
    Ok("#t".to_string())
}

pub fn greater_than(args: &[String]) -> Evaluation {
    let mut prev: i64 = 0;
    let mut prev_usable: bool = false;

    if args.len() < 2 {
        return Err("Racket > function requires at least two arguments.".to_string());
    }

    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => return Err(format!("Could not parse String to i64 when comparing >. String: {}", arg)),
        };
        if prev_usable {
            if prev <= n {
                return Ok("#f".to_string());
            }
        }
        else {
            prev = n;
            prev_usable = true;
        }
    }
    Ok("#t".to_string())
}

pub fn greater_than_or_equal(args: &[String]) -> Evaluation {
    let mut prev: i64 = 0;
    let mut prev_usable: bool = false;

    if args.len() < 2 {
        return Err("Racket >= function requires at least two arguments.".to_string());
    }

    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => return Err(format!("Could not parse String to i64 when comparing >=. String: {}", arg)),
        };
        if prev_usable {
            if prev < n {
                return Ok("#f".to_string());
            }
        }
        else {
            prev = n;
            prev_usable = true;
        }
    }
    Ok("#t".to_string())
}

pub fn min(args: &[String]) -> Evaluation {
    let mut min: i64 = 0;
    let mut min_usable: bool = false;

    if args.is_empty() {
        return Err("Racket min function requires at least one argument.".to_string());
    }

    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => return Err(format!("Could not parse String to i64 when finding min. String: {}", arg)),
        };
        if min_usable {
            if min > n {
                min = n;
            }
        }
        else {
            min = n;
            min_usable = true;
        }
    }
    Ok(min.to_string())
}

pub fn max(args: &[String]) -> Evaluation {
    let mut max: i64 = 0;
    let mut max_usable: bool = false;

    if args.is_empty() {
        return Err("Racket max function requires at least one argument.".to_string());
    }

    for arg in args {
        let n: i64 = match arg.parse::<i64>() {
            Ok(n) => n,
            Err(_) => return Err(format!("Could not parse String to i64 when finding max. String: {}", arg)),
        };
        if max_usable {
            if max < n {
                max = n;
            }
        }
        else {
            max = n;
            max_usable = true;
        }
    }
    Ok(max.to_string())
}

pub fn abs(args: &[String]) -> Evaluation {

    if args.len() != 1 {
        return Err("Racket abs function requires exactly one argument.".to_string());
    }

    let n: i64 = match args[0].parse::<i64>() {
        Ok(n) => n,
        Err(_) => return Err(format!("Could not parse String to i64 when finding absolute value. String: {}", args[0])),
    };
    Ok(n.abs().to_string())
}

#[cfg(test)]
mod std_functions_tests {
    use super::*;
}
