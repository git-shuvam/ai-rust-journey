use std::io::{self, Write};

const ANSWER: i32 = 20;
const MAX_ATTEMPTS: u8 = 5;
const MENU: &str = "===== MENU =====\n\n1. Play\n2. Settings\n3. Exit\n";

fn main() {
    loop {
        println!("{MENU}");

        let input = read_user_input("Enter an OPTION: ");
        println!("Choice: {input}");
        match input {
            1 => {
                println!("Opening Play\n");
                game()
            }
            2 => {
                println!("Opening Settings\n");
                settings();
            }
            3 => break,
            _ => println!("Invalid option"),
        }
    }
}

fn read_user_input(prompt: &str) -> i32 {
    loop {
        print!("{}", prompt);
        io::stdout().flush().expect("Failed to flush STDOUT");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read User input");
        match input.trim().parse::<i32>() {
            Ok(n) => return n,
            Err(_) => println!("Error: Please enter a valid number."),
        }
    }
}

fn game() {
    for attempt in 1..=MAX_ATTEMPTS {
        let user_input: i32 = read_user_input("Guess a number: ");
        if user_input < ANSWER {
            println!("Too small");
        } else if user_input > ANSWER {
            println!("Too large");
        } else {
            println!("Congrats, You WON\n");
            break;
        }
        if attempt == MAX_ATTEMPTS {
            println!("You LOST. The number was {ANSWER}.");
        }
    }
}

fn settings() {
    println!("Coming Soon...")
}
