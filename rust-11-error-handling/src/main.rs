use std::fs;

fn main() {
    // let nums = vec![10, 20, 30];
    // let result = nums.iter().find(|&&x| x == 20);
    // println!("{:?}", result)

    // // let name = Some("Shuvam");
    // let name: Option<&str> = None;
    // match name {
    //     Some(n) => println!("{n}"),
    //     None => println!("No Name"),
    // }

    let file = fs::read_to_string("Hello.txt");
    match file {
        Ok(contents) => println!("{contents}"),
        Err(err) => println!("Error: {err}"),
    }
}
