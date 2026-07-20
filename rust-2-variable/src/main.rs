#![allow(dead_code)]

use std::fmt::Write;

/*

ignore for whole file:      #![allow(dead_code)]
ignore individual function: #[allow(dead_code)]

*/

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

// #[allow(dead_code)]
fn approch1() {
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

// #[allow(dead_code)]
fn approch2() {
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

// #[allow(dead_code)]
fn approch3() {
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

// #[allow(dead_code)]
fn approch4() {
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

fn approch5() {
    let age: &str = "25";
    let age: u8 = age.parse().unwrap();
    let experience = 5;
    let is_adult = age >= 18;

    struct Row<'a> {
        label: &'a str,
        value: String,
    }
    let rows = [
        Row {
            label: "Name",
            value: "Shuvam".to_string(),
        },
        Row {
            label: "Age",
            value: age.to_string(),
        },
        Row {
            label: "Language",
            value: "Rust".to_string(),
        },
        Row {
            label: "Experience",
            value: format!("{experience} years"),
        },
        Row {
            label: "Adult?",
            value: is_adult.to_string(),
        },
    ];

    let width = rows.iter().map(|r| r.label.len()).max().unwrap() + 2;
    for row in rows {
        println!("{:<width$}: {}", row.label, row.value, width = width);
    }
}

fn main() {
    approch5();
    // approch4();
    // approch3();
    // approch2();
    // approch1();
}
