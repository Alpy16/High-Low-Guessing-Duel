use rand::prelude::*;
use std::io;
use std::{thread, time::Duration};

fn main() {
    println!("Lets begin the game!");
    guess_number();
}
fn guess_number() {
    println!("Input your number!");
    let mut player_secret = String::new();
    io::stdin()
        .read_line(&mut player_secret)
        .expect("Failed to read line");
    let player_secret: u32 = match player_secret.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("That's not even a number!");
            return;
        }
    };

    // Gate 2: The Range Check
    if player_secret < 1 || player_secret > 100 {
        println!("Enter a number between 1 and 100.");
        return;
    }

    let mut player_high = 100;
    let mut computer_high = 100;

    let mut player_low = 1;
    let mut computer_low = 1;

    let secret_number = rand::random_range(1..=100);
    println!("Guess the number!");

    loop {
        let mut human_guess = String::new();
        io::stdin()
            .read_line(&mut human_guess)
            .expect("Failed to read line");
        let human_guess: u32 = match human_guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("That's not even a number!");
                continue;
            }
        };

        if human_guess < player_low || human_guess > player_high {
            println!(
                "Your guess is out of bounds! It should be between {} and {}.",
                player_low, player_high
            );
            continue;
        } else if human_guess < secret_number {
            println!("Too low! Try again.");
            player_low = human_guess + 1;
        } else if human_guess > secret_number {
            println!("Too high! Try again.");
            player_high = human_guess - 1;
        } else {
            println!("Congratulations! You've guessed the number!");
            break;
        }
        println!("Computer is thinking...");
        thread::sleep(Duration::from_secs(2));

        let computer_guess = (computer_low + computer_high) / 2;
        println!("Computer guesses: {}", computer_guess);
        if computer_guess < player_secret {
            println!("Computer guessed too low!");
            computer_low = computer_guess + 1;
        } else if computer_guess > player_secret {
            println!("Computer guessed too high!");
            computer_high = computer_guess - 1;
        } else {
            println!("Computer guessed your number! Computer wins!");
            break;
        }
    }
}
