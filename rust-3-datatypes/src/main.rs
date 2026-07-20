#[deny(arithmetic_overflow)]
fn main() {
    let person = ("Shuvam", 25, true); // tuple
    let (name, age, active) = person; // destructure
    let zeros = [0;5]; // item, repeatation
    for x in zeros {
        println!("{}", x)
    }

    // Integer overflow
    let x: u8 = 255;
    println!("{}", x);
    
    println!("{}", x.wrapping_add(1));
    println!("{}", x.saturating_add(1));
    // println!("{}", x.checked_add(1));
    // println!("{}", x.overflowing_add(1));

    // let y = x + 1;
    // println!("{}", y);
    println!("{name}/{age}/{active}")
}
