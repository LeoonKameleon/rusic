use std::io;
use std::io::Write;
mod audio_player;
mod file_loader;

use audio_player::AudioPlayer;


fn main() {
    let mut player = AudioPlayer::new();
    println!("Welcome to rusic!");
    println!("Type help to view commands.");

    loop {
        print!("> ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        let _ = io::stdin().read_line(&mut input);
        input = input.trim().parse().unwrap();
        match input.as_str() {
            "q" => break,
            "f" => {
                player.start();
                println!("Playing: {}", player.name().clone().unwrap_or(String::from("[Unnamed]")).to_string());
            },
            "p" => {
                player.play();
                println!("Playing: {}", player.name().clone().unwrap_or(String::from("[Unnamed]")).to_string());
            },
            "s" => {
                player.pause();
                println!("Paused")
            },
            "help" => {
                println!("Available commands:");
                println!("q - quit");
                println!("f - load audio file and play");
                println!("s - pause audio");
                println!("p - play audio");
            }
            _ => println!("Unrecognized input"),
        }
    }
}
