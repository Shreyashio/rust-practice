use std::cmp::Ordering;
use std::io;

use rand::Rng;

fn main() {
    println!("Hello Shreyash, Welcome to Guessing Game...");
    println!("Please guess a number from 1 to 100");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    loop{
        println!("Please input your guess.");

        let mut guess = String::new();
        
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess:u32  = guess.trim().parse().expect("Please type a number");

        println!("You Guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Guess a bigger number..."),
            Ordering::Greater => println!("Guess a Smaller number..."),
            Ordering::Equal => {
                println!("Yeahh!, You Win!!");
                break;
            }
        }
    }
}