fn main() {
    // // Infinite loop
    // loop {
    //     println!("Hello");
    // }

    // // break from loop
    // let mut count = 0;
    // loop {
    //     count += 1;
    //     if count == 5 {
    //         break;
    //     }
    // }
    // println!("{count}");

    // // return value from loop
    // let mut number = 0;
    // let result = loop {
    //     number += 1;
    //     if number == 5 {
    //         break number * 10;
    //     }
    // };
    // println!("{result}");

    // // While loop
    // let mut count = 1;
    // while count <= 5 {
    //     println!("{count}");
    //     count += 1;
    // }

    // // for loop
    // for i in 1..5 {
    //     println!("{i}")
    // }

    // // for; inclusive range
    // for i in 1..=5 {
    //     println!("{i}")
    // }

    // // Iterate arrays
    // let numbers = [10, 20, 30];
    // for n in numbers{
    //     println!("{n}");
    // }

    // // Iterate with index
    // let fruits = ["Apple", "Banana", "Orange"];
    // for (index, fruit) in fruits.iter().enumerate(){
    //     println!("{index}: {fruit}");
    // }

    // // continue
    // for i in 1..=5 {
    //     if i == 3 {
    //         continue;
    //     }
    //     println!("{i}");
    // }

    // // break
    // for i in 1..=10 {
    //     if i == 6 {
    //         break;
    //     }
    //     println!("{i}")
    // }

    // // 10. Nested loops
    // for row in 1..=3 {
    //     for col in 1..=3 {
    //         println!("({row},{col})");
    //     }
    //     println!();
    // }

    // // 11. Loop labels
    // 'outer: for i in 1..=3{
    //     for j in 1..=3{
    //         if i == 2 && j == 2 {
    //             break 'outer;
    //         }
    //         println!("{i} {j}");
    //     }
    // }

    // // 12.; match
    // let number = 2;
    // match number {
    //     1 => println!("One"),
    //     2 => println!("Two"),
    //     3 => println!("Three"),
    //     _ => println!("Unknown"),
    // }

    // // 13. Match multiple values
    // let number = 4;
    // match number {
    //     1| 2 => println!("Small"),
    //     3| 4 => println!("Medium"),
    //     _ => println!("Large"),
    // }

    // // 14. Match range
    // let marks = 88;
    // match marks {
    //     90..=100 => println!("A"),
    //     75..=89 => println!("B"),
    //     50..=74 => println!("C"),
    //     _ => println!("Fail"),
    // }

    // // 15. Match with variable
    // let point = (3, 0);
    // match point {
    //     (0, 0) => println!("Origin"),
    //     (_, 0) => println!("X axis"),
    //     (0, _) => println!("Y axis"),
    //     _ => println!("Somewhere else"),
    // }

    // // 16. Match guards
    // let number = 8;
    // match number {
    //     n if n % 2 == 0 => println!("Even"),
    //     _ => println!("Odd"),
    // }

    // 17. `_` wildcard
    match 100 {
        1 => println!("One"),
        _ => println!("Anything"),
    }
}
