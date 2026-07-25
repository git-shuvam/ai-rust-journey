fn print(s: &str) {
    println!("{s}")
}

fn uppercase(s: &mut String) {
    s.make_ascii_uppercase();
}

fn main() {
    let mut name = String::from("Shuvam");
    print(&name);
    uppercase(&mut name);
    print(&name);
    print(&name);
    print(&name);
}
