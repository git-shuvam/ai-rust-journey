fn show_tasks(tasks: &[String]) {
    println!("\nTasks:");
    for (i, task) in tasks.iter().enumerate() {
        println!("{}. {}", i + 1, task);
    }
}

fn main() {
    let mut tasks = Vec::new();
    tasks.push(String::from("Learn ownership"));
    tasks.push(String::from("Learn borrowing"));
    tasks.push(String::from("Learn TODO app"));
    show_tasks(&tasks);
    tasks.pop();
    println!("\nAfter removing last task:");
    show_tasks(&tasks);
}
