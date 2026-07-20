
const LABELS: [&str; 6] = ["Name", "Age", "Height", "Developer", "Grade", "Lucky No."];
fn main(){
    let name = "Shuvam";
    let age: i8 = 25;
    let height:f32 = 5.9;
    let is_developer: bool = true;
    let grade = 'A';
    let lucky_no: u8 = 7;
    let profile = (name, age, height);
    let fav_numbers = [4, 100, 21, 677, 000];

    let width: usize = LABELS
        .iter()
        .map(|r| r.len())
        .max()
        .unwrap() + 2;
    println!("
{label_0:<width$}: {name}
{label_1:<width$}: {age}
{label_2:<width$}: {height}
{label_3:<width$}: {is_developer}
{label_4:<width$}: {grade}
{label_5:<width$}: {lucky_no}
", 
label_0=LABELS[0],
label_1=LABELS[1],
label_2=LABELS[2],
label_3=LABELS[3],
label_4=LABELS[4],
label_5=LABELS[5],
);
    let (_name, _age, _height) = profile;
    println!("{_name}/{_age}/{_height}");
    println!("3rd favourit number: {}", fav_numbers[2]);
    println!("{:?}", [5; 3]);

}
