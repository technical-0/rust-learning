mod calculator;
use calculator::{Calculation, Operation, calculate_and_record, print_history};
use std::io;

fn main() {
    let mut input: String = String::new();
    let mut history: Vec<Calculation> = Vec::new();

    println!("Rust Calculator");
    println!("Enter an expression, 'history', or 'exit'.");

    loop {
        input.clear();
        match io::stdin().read_line(&mut input) {
            Ok(0) => break,
            Ok(_) => {}
            Err(error) => {
                eprintln!("Failed to read input: {}", error);
                break;
            }
        }

        match input.trim() {
            "history" => {
                print_history(&history);
                continue;
            }
            "exit" => {
                println!("Exiting calculator...");
                break;
            }
            _ => {
                let parts: Vec<&str> = input.split_whitespace().collect();
                if parts.len() != 3 {
                    println!("Invalid expression.");
                    continue;
                }
                let a: f64 = match parts[0].parse::<f64>() {
                    Ok(value) => value,
                    Err(_) => {
                        println!("Invalid number.");
                        continue;
                    }
                };
                let b: f64 = match parts[2].parse::<f64>() {
                    Ok(value) => value,
                    Err(_) => {
                        println!("Invalid number.");
                        continue;
                    }
                };
                let operator: Operation = match Operation::from_symbol(parts[1]) {
                    Some(op) => op,
                    None => {
                        println!("Invalid operator.");
                        continue;
                    }
                };
                match calculate_and_record(operator, a, b, &mut history) {
                    Ok(()) => {}
                    Err(error) => {
                        println!("Error: {:?}", error);
                        continue;
                    }
                }
            }
        }
    }
}
