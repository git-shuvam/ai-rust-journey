#![allow(dead_code)]

enum Command {
    Quit,
    Echo(String),
    Add(i32, i32),
    Login { user: String, ip: String },
    Logout,
}
fn main() {
    let x = None::<i32>;

    if let Some(v) = x {
        println!("{v}");
    }
}

// fn main() {
//     // let cmd = Command::Echo(String::from("Rust"));
//     // let cmd = Command::Quit;
//     // let cmd = Command::Login {
//     //     user: String::from("me"),
//     //     ip: String::from("0.0.0.0"),
//     // };
//     let cmd = Command::Logout;

//     match cmd {
//         Command::Quit => println!("Bye"),
//         Command::Echo(msg) => {
//             println!("{msg}");
//         }
//         Command::Add(a, b) => {
//             println!("{}", a + b)
//         }
//         Command::Login { user, ip } => {
//             println!("{user}");
//             println!("{ip}");
//         }
//         Command::Logout => {
//             println!("bye, bye")
//         }
//     }
// }
