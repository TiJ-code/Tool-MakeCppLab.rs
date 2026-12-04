use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <name>", args[0]);
        std::process::exit(1);
    }

    let name = &args[1];

    println!("Creating project: {name}")
}
