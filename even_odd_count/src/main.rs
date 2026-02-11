

use std::io::{self, Read, Write};

fn main() {
    
    print!("Enter the numbers seperated by space: ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    let numbers: Vec<i16> = input
        .trim()
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();
    
    let mut even:i8 = 0;
    let mut odd:i8 = 0;

    for nums in numbers{
        if nums %2 ==0 {
            even += 1;
        }
        else{
            odd += 1;
        }
    }
    println!("Even : {even}, Odd : {odd}");
}
