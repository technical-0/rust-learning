# Project 2: Command-Line Calculator

## Description

A command-line calculator written in Rust that performs basic
arithmetic operations, handles errors, and maintains a history
of successful calculations.

## Features

- Addition, subtraction, multiplication, and division
- Interactive expression input
- Division-by-zero protection
- Invalid input and operator handling
- Calculation history
- Modular code organization
- Nine automated unit tests

## Concepts Learned

- Enums and custom data types
- Implementation blocks (`impl`)
- Methods and associated functions
- Custom error types
- Error handling using `Result<T, E>` and `Option<T>`
- Error propagation using the `?` operator
- Ownership, moves, and borrowing
- The `Copy` trait
- Structs, vectors, and slices
- Modules and visibility using `pub`
- String parsing and input validation
- Unit testing using `assert!`, `assert_eq!`, and `matches!`
- Idiomatic Rust practices using Clippy

## Challenges

The most challenging concept was understanding how to create,
return, and handle custom errors. Learning the `?` operator
helped me understand how errors can be propagated between
functions without repetitive pattern matching.

Another challenge was understanding ownership transfers,
particularly why primitive numerical types are copied while
custom types are moved unless they implement the `Copy` trait.

Integrating command parsing also required combining several
previously learned concepts, including pattern matching,
string manipulation, and error handling.

## Project Structure

```text
02-calculator/
├── src/
│   ├── main.rs
│   └── calculator.rs
├── Cargo.toml
├── Cargo.lock
└── README.md
```

- `main.rs`: Handles user input and application control flow.
- `calculator.rs`: Contains mathematical operations, custom
  errors, calculation history, and unit tests.

## Running the Project

```bash
cargo run
```

## Example Usage

```text
10 + 5
10 + 5 = 15

10 / 0
Error: DivisionByZero

history
Calculation History:
10 + 5 = 15

Total successful calculations: 1
```

Enter `exit` to terminate the program.

## Testing

```bash
cargo test
```

All nine unit tests pass.

## Code Quality

```bash
cargo fmt
cargo clippy --all-targets
```

The project compiles without warnings.

## Limitations

- Expressions must contain two operands separated from the
  operator by whitespace.
- Calculation history is stored in memory and is not retained
  after the program exits.
- Complex expressions and operator precedence are not supported.
