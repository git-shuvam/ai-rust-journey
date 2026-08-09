#![allow(dead_code)]

fn sum(nums: &[i32]) {
    let mut total = 0;
    for n in nums {
        total += *n;
    }
    println!("{total}")
}
fn main() {
    /*
    // Array
    let nums: [i32; 4] = [10, 20, 30, 40];
    println!("{}", nums[0]);
    println!("{}", nums[3]);

    // Mutating Array
    let mut nums = [10, 20, 30, 40];
    nums[1] = 50;
    println!("{:?}", nums);
    for n in &nums {
        println!("{n}");
    }
    println!("{:?}", nums);
    // Slice(&[T])
    let nums = [10, 20, 30, 40];
    let part = &nums[1..4];
    println!("{:?}", part);
    //
    let nums = [10, 20, 30, 40];
    sum(&nums);
    // Vector
    let mut nums = vec![10, 20, 30];
    println!("{:?}", nums);
    nums.push(40);
    println!("{:?}", nums);
    */
    // Creating Empty Vector
    // let mut nums: Vec<i32> = Vec::new();
    // println!("{:?}", nums);
    // nums.push(10);
    // println!("{:?}", nums);
    // nums.push(20);
    // println!("{:?}", nums);
    // nums.push(30);
    // println!("{:?}", nums);
    // println!("length: {:?}", nums.len());

    // let value = nums.pop();
    // println!("pop: {:?}", value);
    // println!("{:?}", nums);
    // let value = nums.pop();
    // println!("pop: {:?}", value);
    // println!("{:?}", nums);
    // let value = nums.pop();
    // println!("pop: {:?}", value);
    // println!("{:?}", nums);
    // println!("length: {:?}", nums.len());
    // println!("{:?}", nums.get(100));

    let mut tasks: Vec<String> = Vec::new();
    tasks.push(String::from("Study"));
    tasks.push(String::from("Excercise"));
    println!("{:?}", tasks);
    tasks.sort();
    println!("{:?}", tasks);
}
