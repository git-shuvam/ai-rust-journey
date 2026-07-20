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

fn main() {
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
