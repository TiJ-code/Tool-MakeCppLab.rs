use std::{env, fs};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <name>", args[0]);
        std::process::exit(1);
    }

    let name = &args[1];

    println!("Creating project: {name}");

    if let Err(error) = fs::create_dir_all(name) {
        eprintln!("Failed to create project directory: {error}");
        std::process::exit(1);
    }
}
