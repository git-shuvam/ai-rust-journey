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
    println!(
        "\
{sep}
 {APP_NAME}
{sep}

{Name:<width$} : {name}
{Age:<width$} : {age}
{Language:<width$} : {language}
{Experience:<width$} : {experience} years

{Adult:<width$} : {is_adult}

{sep}",
        Name = labels[0],
        Age = labels[1],
        Language = labels[2],
        Experience = labels[3],
        Adult = labels[4],
    )
}
