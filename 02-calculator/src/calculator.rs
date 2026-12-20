pub enum Operation {
    Add,
    Subtract,
    Multiply,
    Divide,
}

pub struct Calculation {
    operation: Operation,
    a: f64,
    b: f64,
    result: f64,
}

impl Operation {
    fn calculate(&self, a: f64, b: f64) -> Result<f64, CalculatorError> {
        match self {
            Self::Divide if b == 0.0 => Err(CalculatorError::DivisionByZero),
            Self::Add => Ok(a + b),
            Self::Subtract => Ok(a - b),
            Self::Multiply => Ok(a * b),
            Self::Divide => Ok(a / b),
        }
    }

    fn symbol(&self) -> &str {
        match self {
            Self::Add => "+",
            Self::Subtract => "-",
            Self::Multiply => "*",
            Self::Divide => "/",
        }
    }

    pub fn from_symbol(symbol: &str) -> Option<Self> {
        match symbol {
            "+" => Some(Operation::Add),
            "-" => Some(Operation::Subtract),
            "*" => Some(Operation::Multiply),
            "/" => Some(Operation::Divide),
            _ => None,
        }
    }
}

pub fn calculate_and_record(
    operation: Operation,
    a: f64,
    b: f64,
    history: &mut Vec<Calculation>,
) -> Result<(), CalculatorError> {
    let result = operation.calculate(a, b)?;
    println!("{} {} {} = {}", a, operation.symbol(), b, result);
    history.push(Calculation {
        operation,
        a,
        b,
        result,
    });
    Ok(())
}

pub fn print_history(history: &[Calculation]) {
    println!();
    println!("Calculation History:");
    for calculation in history {
        println!(
            "{} {} {} = {}",
            calculation.a,
            calculation.operation.symbol(),
            calculation.b,
            calculation.result
        );
    }
    println!();
    println!("Total successful calculations: {}", history.len());
}

// Error for dividing by zero
#[derive(Debug)]
pub enum CalculatorError {
    DivisionByZero,
}

// Unit tests for calculator
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_addition() {
        let operation = Operation::Add;
        let result = operation.calculate(10.0, 5.0);

        assert!(matches!(result, Ok(15.0)));
    }

    #[test]
    fn test_subtraction() {
        let operation = Operation::Subtract;
        let result = operation.calculate(10.0, 5.0);

        assert!(matches!(result, Ok(5.0)));
    }

    #[test]
    fn test_multiplication() {
        let operation = Operation::Multiply;
        let result = operation.calculate(10.0, 5.0);

        assert!(matches!(result, Ok(50.0)));
    }

    #[test]
    fn test_division() {
        let operation = Operation::Divide;
        let result = operation.calculate(10.0, 5.0);

        assert!(matches!(result, Ok(2.0)));
    }

    #[test]
    fn test_divide_by_zero() {
        let operation = Operation::Divide;
        let result = operation.calculate(5.0, 0.0);

        assert!(matches!(result, Err(CalculatorError::DivisionByZero)));
    }

    #[test]
    fn test_valid_operator_parsing() {
        assert!(matches!(Operation::from_symbol("+"), Some(Operation::Add)));
        assert!(matches!(
            Operation::from_symbol("-"),
            Some(Operation::Subtract)
        ));
        assert!(matches!(
            Operation::from_symbol("*"),
            Some(Operation::Multiply)
        ));
        assert!(matches!(
            Operation::from_symbol("/"),
            Some(Operation::Divide)
        ));
    }

    #[test]
    fn test_invalid_operator_parsing() {
        assert!(Operation::from_symbol("%").is_none());
    }

    #[test]
    fn test_successful_record() {
        let mut history: Vec<Calculation> = Vec::new();
        let operation_add = Operation::Add;
        let operation_subtract = Operation::Subtract;
        let operation_multiply = Operation::Multiply;
        let operation_divide = Operation::Divide;

        assert!(matches!(
            calculate_and_record(operation_add, 10.0, 5.0, &mut history),
            Ok(())
        ));
        assert!(matches!(
            calculate_and_record(operation_subtract, 10.0, 5.0, &mut history),
            Ok(())
        ));
        assert!(matches!(
            calculate_and_record(operation_multiply, 10.0, 5.0, &mut history),
            Ok(())
        ));
        assert!(matches!(
            calculate_and_record(operation_divide, 10.0, 5.0, &mut history),
            Ok(())
        ));

        assert_eq!(history.len(), 4);
    }

    #[test]
    fn test_unsuccessful_record() {
        let mut history: Vec<Calculation> = Vec::new();
        let operator = Operation::Divide;

        assert!(matches!(
            calculate_and_record(operator, 5.0, 0.0, &mut history),
            Err(CalculatorError::DivisionByZero)
        ));

        assert!(history.is_empty());
    }
}
