use std::io::{self, Write};

fn parse_age(input: &str) -> Result<u8, String> {
    // let age = match input.trim().parse::<u8>() {
    //     Ok(age) => age,
    //     Err(_) => return Err("Age must be a valid number".to_string()),
    // };
    let age = input
        .trim()
        .parse::<u8>()
        .map_err(|_| "Age must be a valid number".to_string())?;

    if age > 120 {
        return Err("Age is unrealistic".to_string());
    }
    Ok(age)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Age Validator!!");

    print!("Enter an age: ");
    io::stdout().flush()?;

    let mut user_age = String::new();
    io::stdin().read_line(&mut user_age)?;

    match parse_age(&user_age) {
        Ok(age) => println!("Valid age: {age}"),
        Err(e) => println!("Error: {e}"),
    }
    Ok(())
}
