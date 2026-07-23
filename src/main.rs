use rand::prelude::*;
#[allow(unused_variables)]
#[allow(dead_code)]
use std::cmp::Ordering;
use std::{collections::btree_set, io};

// Define struct to hold player name and detail
#[derive(Debug)]
#[allow(dead_code)]
struct Player {
    name: String,
    wins: u32,
}
#[derive(Debug)]
#[allow(dead_code)]
#[derive(PartialEq)]
enum GameState {
    Playing,
    Quitting,
}

impl Player {
    fn new(wins: u32) -> Self {
        println!("****************************");
        println!("WELCOME TO THE GUESSING GAME");
        println!("****************************");

        println!("\nPlease Enter Your Full Name (First Name, Last Name)");
        let mut name = String::new();

        io::stdin()
            .read_line(&mut name)
            .expect("Failed to read line");

        let name = name.trim().to_string();

        Self { name: name, wins }
    }

    fn accept_input(&self) -> String {
        // Prompt the user for a number
        println!("Please enter a number: ");
        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        guess
    }

    //  implement getters
    fn name(&self) -> String {
        let mut name = String::new();

        io::stdin()
            .read_line(&mut name)
            .expect("Failed to read line");
        name
    }

    fn wins(&self, wins: u32) -> u32 {
        wins
    }
}

fn get_user_state() -> GameState {
    println!("GAME MENU");
    println!("Choose a state:");
    println!("1. Playing");
    println!("2. Quitting");

    let mut choice = String::new();
    io::stdin()
        .read_line(&mut choice)
        .expect("Failed to read line");

    let choice = choice.trim().to_lowercase();

    match choice.as_str() {
        "1" | "playing" => GameState::Playing,
        "2" | "quitting" => GameState::Quitting,
        _ => {
            println!("Invalid choice, defaulting to playing");
            GameState::Playing
        }
    }
}
fn play_round(player: &mut Player) {
    // Define secret number using rand
    let secret_number = rand::rng().random_range(1..=100);
    println!("New round! I am thinking of a number between 1 and 100");

    loop {
        // accept the player's guess as input
        let guess_string = player.accept_input();

        // convert the player's guess from string into integer
        let guess_int: u32 = match guess_string.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number");
                continue;
            }
        };

        // compare user input against secret number
        match guess_int.cmp(&secret_number) {
            Ordering::Less => {
                println!("The number you guessed is less than the actual number");
                continue;
            }
            Ordering::Greater => {
                println!("The number you guessed is greater than the actual number");
                continue;
            }
            Ordering::Equal => {
                println!("Congratulations! You guessed the right number");
                player.wins += 1;
                break;
            }
        }
    }
}

fn main() {
    let mut player = Player::new(0);

    println!("Welcome to the guessing game, {:?}", player.name);

    println!("====================");
    println!("LET'S BEGIN THE GAME");
    println!("====================");

    let mut state = GameState::Playing;

    while state == GameState::Playing {
        play_round(&mut player);
        state = get_user_state();
    }

    println!(
        "Thanks for playing {}! Final wins: {}",
        player.name, player.wins
    )
}
