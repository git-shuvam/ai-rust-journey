use crate::database::query;

pub fn connect() {
    query::all();
    println!("Connecting DB!")
}
