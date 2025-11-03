use colored::Colorize;
use rand::Rng;
use std::io;
use std::{cmp::Ordering, io::Write};

fn get_random_number_range(from: u8, to: u8) -> u8 {
    rand::rng().random_range(from..=to)
}

fn main() -> io::Result<()> {
    println!("{}\n", String::from("Welcome to guess game").green().bold());

    let random_number = get_random_number_range(0, 100);
    let mut remaining = 5;

    while remaining != 0 {
        print!("{}", String::from("Please guess the number: ").yellow());

        // get user input and store it
        let mut user_input = String::new();
        std::io::stdout().flush()?;
        std::io::stdin().read_line(&mut user_input)?;

        // parse user input to u8
        let user_input = match user_input.trim().parse::<u8>() {
            Ok(v) => {
                if v > 100 {
                    println!(
                        "{}",
                        String::from("please enter a number between 0..100").red()
                    );
                    continue;
                }
                v
            }
            Err(_) => {
                println!("{}", String::from("please enter a number!").red());
                continue;
            }
        };

        // match user input with cmp
        match user_input.cmp(&random_number) {
            Ordering::Less => println!("{}", String::from("incorrect. guessed to less").red()),
            Ordering::Greater => println!("{}", String::from("incorrect. guessed to great").red()),
            Ordering::Equal => {
                println!("\n{}", String::from("you win").green().bold());
                std::process::exit(1)
            }
        }
        remaining -= 1;
        continue;
    }

    println!("\n{}", String::from("you loss").red().bold());
    Ok(())
}
