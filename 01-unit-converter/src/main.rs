use std::f64::consts::PI;
use std::io;

fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

fn fahrenheit_to_celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) * 5.0 / 9.0
}

fn degrees_to_radians(degrees: f64) -> f64 {
    degrees * PI / 180.0
}

fn radians_to_degrees(radians: f64) -> f64 {
    180.0 * radians / PI
}

fn read_number(input: &mut String) -> Result<f64, std::num::ParseFloatError> {
    input.clear();
    io::stdin().read_line(input).expect("Failed to read line");
    input.trim().parse::<f64>()
}
fn main() {
    let mut input: String = String::new();

    loop {
        input.clear();
        println!("Engineering Unit Converter");
        println!();
        println!("1. Celsius to Fahrenheit");
        println!("2. Fahrenheit to Celsius");
        println!("3. Degrees to Radians");
        println!("4. Radians to Degrees");
        println!("5. Exit");
        println!();
        println!("Select an option:");
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        let choice = match input.trim().parse::<u32>() {
            Ok(choice) => choice,
            Err(_) => {
                println!("Invalid menu selection.");
                continue;
            }
        };

        match choice {
            1 => {
                println!("Enter temperature in Celsius:");
                match read_number(&mut input) {
                    Ok(celsius) => {
                        println!(
                            "{:.2} Celsius = {:.2} Fahrenheit",
                            celsius,
                            celsius_to_fahrenheit(celsius)
                        );
                    }
                    Err(_) => {
                        println!("Invalid number entered.");
                    }
                }
            }
            2 => {
                println!("Enter temperature in Fahrenheit:");
                match read_number(&mut input) {
                    Ok(fahrenheit) => {
                        println!(
                            "{:.2} Fahrenheit = {:.2} Celsius",
                            fahrenheit,
                            fahrenheit_to_celsius(fahrenheit)
                        );
                    }
                    Err(_) => {
                        println!("Invalid number entered.");
                    }
                }
            }
            3 => {
                println!("Enter angle in degrees:");
                match read_number(&mut input) {
                    Ok(degrees) => {
                        println!(
                            "{:.2} Degrees = {:.4} Radians",
                            degrees,
                            degrees_to_radians(degrees)
                        );
                    }
                    Err(_) => {
                        println!("Invalid number entered.");
                    }
                }
            }
            4 => {
                println!("Enter angle in radians:");
                match read_number(&mut input) {
                    Ok(radians) => {
                        println!(
                            "{:.4} Radians = {:.2} Degrees",
                            radians,
                            radians_to_degrees(radians)
                        );
                    }
                    Err(_) => {
                        println!("Invalid number entered.");
                    }
                }
            }
            5 => {
                println!("Exiting...");
                break;
            }
            _ => {
                println!("Invalid option selected.");
            }
        }
    }
}

// Unit tests for the conversion functions
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_celsius_to_fahrenheit() {
        assert_eq!(celsius_to_fahrenheit(0.0), 32.0);
        assert_eq!(celsius_to_fahrenheit(-40.0), -40.0);
    }

    #[test]
    fn test_fahrenheit_to_celsius() {
        assert_eq!(fahrenheit_to_celsius(212.0), 100.0);
        assert_eq!(fahrenheit_to_celsius(32.0), 0.0);
    }

    #[test]
    fn test_degrees_to_radians() {
        assert!((degrees_to_radians(180.0) - PI).abs() < 1e-10);
        assert!((degrees_to_radians(90.0) - (PI / 2.0)).abs() < 1e-10);
    }

    #[test]
    fn test_radians_to_degrees() {
        assert!((radians_to_degrees(PI) - 180.0).abs() < 1e-10);
        assert_eq!(radians_to_degrees(0.0), 0.0);
    }
}
