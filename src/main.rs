use std::io;
use::std::cmp::Ordering;
use rand::Rng;

fn main() {
    println!("Welcome to number Guessing Game!");
    println!("--------------------------------");
    let secret_number = rand::rng().random_range(1..=100);
    println!("The secret number is: {}", secret_number);
    println!("--------------------------------");
    loop {
        println!("Guess the number");
        let mut guess = String::new();   
        io::stdin().read_line(&mut guess).expect("Failed to read line");
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        println!("You guessed: {}", guess);
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("--- Too Small! ---"),
            Ordering::Greater => println!("--- Too Large! ---"),
            Ordering::Equal => {
                println!("----- You Win! -----");
                break;
            }
        };
    }
}
