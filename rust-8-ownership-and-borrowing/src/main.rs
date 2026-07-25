#[derive(Clone)]
struct User {
    name: String,
    city: String,
}

fn print(user: User) -> User {
    println!("{}/{}", user.name, user.city);
    user
}

fn main() {
    let user = User {
        name: String::from("Me"),
        city: String::from("Knowhere"),
    };
    println!("{}", user.name);
    let user2 = user.clone();
    println!("{}", user2.name);
    println!("{}", user.name);

    let user = print(user);
    println!("{}", user.name);
}
