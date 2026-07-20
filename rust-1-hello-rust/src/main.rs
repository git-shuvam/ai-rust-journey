fn main() {
    // println!("Hello, Shuvam!\nWelcome to Rust!");
    // // f-string
    // // let pi = 3.141592;
    // println!("Pi is = {pi:.3}", pi = 3.141592);

    // // justify
    // println!("|{:>10}|", "Rust");
    // println!("|{:<10}|", "Rust");
    // println!("|{:^10}|", "Rust");

    // // macros format
    // let name = "Shuvam";
    // let message = format!("Hello {name}!");
    // println!("{message}");

    let name = "Shuvam";
    let lucky_number = 7;
    let pi = std::f64::consts::PI;
    println!("Hello, {name}\nYour lucky number is {lucky_number}.\nPi (2 decimals): {pi:.2}");
    println!("{:?}", "Shuvam");

    println!("{pi}");
    println!("{pi:.2}");
    println!("{pi:.5}");
    println!("{pi:>10.2}");
}
