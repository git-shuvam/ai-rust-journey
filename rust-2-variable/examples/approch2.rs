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

    let labels = ["Name", "Age", "Language", "Experience", "Adult?"];
    let width = labels.iter().map(|label| label.len()).max().unwrap() + 2;

    let sep = "===========================";
    let mut details = String::new();
    writeln!(&mut details, "{sep}").unwrap();
    writeln!(&mut details, " {APP_NAME}").unwrap();
    writeln!(&mut details, "{sep}\n").unwrap();
    writeln!(&mut details, "{l:<width$} : {name}", l = labels[0]).unwrap();
    writeln!(&mut details, "{l:<width$} : {age}", l = labels[1]).unwrap();
    writeln!(&mut details, "{l:<width$} : {language}", l = labels[2]).unwrap();
    writeln!(&mut details, "{l:<width$} : {experience}\n", l = labels[3]).unwrap();
    writeln!(
        &mut details,
        "{l:<width$} : {is_adult}\n\n{sep}",
        l = labels[4]
    )
    .unwrap();
    println!("{details}")
}
