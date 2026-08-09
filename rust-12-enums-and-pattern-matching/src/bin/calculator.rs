/*
Mini Project
Create a simple CLI calculator.
Choose:

1 Add
2 Subtract
3 Multiply
4 Divide
5 Exit
Use:
enum Operation {
    Add,
    Subtract,
    Multiply,
    Divide,
    Exit,
}
Then:
Read user choice.
Convert it into Operation.
Use match.
Ask for two numbers.
Perform the operation.
Handle invalid choices gracefully.
*/

use std::io::{self, Write};

enum Operation {
    Add,
    Subtract,
    Multiply,
    Divide,
    Exit,
}

fn read_input(prompt: &str) -> String {
    print!("{prompt}");
    io::stdout().flush().expect("Failed to flush stdout");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");
    input.trim().to_string()
}

fn main() {
    loop {
        println!("\n1. Add\n2. Subtract\n3. Multiply\n4. Divide\n5. Exit");

        let operation = match read_input("Choose an operation: ").as_str() {
            "1" => Operation::Add,
            "2" => Operation::Subtract,
            "3" => Operation::Multiply,
            "4" => Operation::Divide,
            "5" => Operation::Exit,
            _ => {
                println!("Invalid choice. Please choose 1-5.");
                continue;
            }
        };

        if let Operation::Exit = operation {
            println!("Goodbye!");
            break;
        }

        let first = match read_input("Enter the first number: ").parse::<f64>() {
            Ok(number) => number,
            Err(_) => {
                println!("Invalid number.");
                continue;
            }
        };

        let second = match read_input("Enter the second number: ").parse::<f64>() {
            Ok(number) => number,
            Err(_) => {
                println!("Invalid number.");
                continue;
            }
        };

        let result = match operation {
            Operation::Add => first + second,
            Operation::Subtract => first - second,
            Operation::Multiply => first * second,
            Operation::Divide => {
                if second == 0.0 {
                    println!("Cannot divide by zero.");
                    continue;
                }
                first / second
            }
            Operation::Exit => unreachable!(),
        };

        println!("Result: {result}");
    }
}
