use std::fmt::Write;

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
    let is_adult = age >= 18;

    let rows = [
        ("Name", name.to_string()),
        ("Age", age.to_string()),
        ("Language", language.to_string()),
        ("Experience", format!("{experience} years")),
        ("Adult?", is_adult.to_string()),
    ];
    let width = rows.iter().map(|(label, _)| label.len()).max().unwrap() + 2;

    let sep = "===========================";
    let mut details = String::new();
    writeln!(&mut details, "{sep}\n {APP_NAME}\n{sep}").unwrap();
    for (l, v) in rows {
        writeln!(&mut details, "{l:<width$}: {v}").unwrap();
    }
    writeln!(&mut details, "\n{sep}").unwrap();
    println!("{details}");
}
