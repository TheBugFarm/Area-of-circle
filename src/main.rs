use std::io;
fn main() {
    const PI: f32 = 3.14;
    let mut radius = String::new();
    println!("Enter the radius");
    io::stdin()
        .read_line(&mut radius)
        .expect("Failed to read input");
    let radius: f32 = match radius.trim().parse() {
        Ok(number) => number,
        Err(_) => {
            println!("Invalid Input");
            return;
        }
    };
    let area: f32 = PI * radius * radius;
    println!("Area = {area}");
}