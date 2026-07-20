/*
==============================
 Developer Profile
==============================

Name      : Shuvam
Age       : 25
Language  : Rust
Experience: 5 years

Adult?    : true

==============================
*/
const APP_NAME: &str = "Developer Profile";

fn main() {
    let name = "Shuvam";
    let age: &str = "25";
    let age: u8 = age.parse().unwrap();
    let language = "Rust";
    let experience = 5;

    let is_adult = true;

    let sep = "===========================";
    let mut details = format!("{sep}");
    details = format!("{details}\n {APP_NAME}");
    details = format!("{details}\n{sep}\n");
    details = format!("{details}\n");
    details = format!("{details}{:<10}: {name}\n", "Name");
    details = format!("{details}{:<10}: {age}\n", "Age");
    details = format!("{details}{:<10}: {language}\n", "Language");
    details = format!("{details}{:<10}: {experience} years\n\n", "Experience");
    details = format!("{details}{:<10}: {is_adult}\n\n{sep}", "Adult?");
    println!("{details}");
}
